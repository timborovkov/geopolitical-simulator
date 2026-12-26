//! China, Japan, India, Myanmar and North Korea.
//!
//! Background around 1 January 2000: China was negotiating its way into the world trade
//! rules, laying off workers of state firms and seeing tens of millions leave the
//! villages. Japan had a decade of bad loans, few children, almost no energy of its own
//! and a constitution that renounces war. India's farms waited for the monsoon, its grid
//! lost much of its power, its programmers were in demand, and Kashmir was claimed by
//! both India and Pakistan. Myanmar's generals had ceasefires with many armed groups of
//! the borderlands, had kept universities shut for years and were beginning to sell gas.
//! North Korea was coming out of a famine. Taiwan, Kashmir and the two Koreas are
//! worded neutrally. Everything that happens in these chains is fiction.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    // ---- China -------------------------------------------------------------------
    chain("chn_door", "China and World Trade", Nation("CHN"), &[], &[
        step("terms", "Joining the Trade Organisation", "scroll",
            "To join the World Trade Organization, China must open its markets for cars, grain and insurance. Industry would gain access to foreign buyers, while farmers and state firms would face new competition. The chief negotiator asks for instructions.",
            &[
                choose("Accept the terms", "Use foreign competition to force reforms at home.")
                    .pay(20, 0).does(&[For(Income, 20, 2200), Mood(Of::Business, 8), Mood(Of::Farmers, -6), With("USA", 6), With("DEU", 4)]).mark("chn_joined").then("port", 700, 1100),
                choose("Demand longer transition periods", "Protect farmers and state firms, with a risk that talks fail.")
                    .odds(55, Abroad, &[(Likes("USA", 10), 8, "good relations with Washington")], &[For(Income, 16, 2200), Mood(Of::Farmers, 4), Now(Prestige, 3)], &[With("USA", -4), For(Income, 5, 1200)]).then("port", 700, 1100),
                choose("Submit the treaty to parliament", "Let deputies examine every article in public.")
                    .only(VOTE).pay(15, 0).does(&[Legit(5), For(Income, 14, 2000), Votes(3)]).then("port", 700, 1100),
                choose("Test it in one coastal province", "Limit the effects before the whole country opens.")
                    .only(CLOSED).pay(8, 0).does(&[For(Income, 11, 1800), Loyal(2), Plant(Good::Consumer, 1)]).then("port", 700, 1100),
                choose("Stay outside for now", "Protect domestic firms and accept slower growth.")
                    .does(&[Mood(Of::CivilService, 5), Loyal(4), For(Income, -6, 900)]).then("port", 700, 1100),
            ]),
        step("port", "The Export Boom", "package",
            "A coastal port now loads a ship every forty minutes. Chinese factories supply the world with toys, clothes and household goods. Foreign governments complain about the competition, and wages remain low.",
            &[
                choose("Produce more at low prices", "Expand exports at the expense of wages and foreign relations.")
                    .does(&[Plant(Good::Consumer, 3), Now(Cash, 15), With("USA", -6), Mood(Of::Labour, -5)]).mark("chn_cheap").then("copy", 800, 1200),
                choose("Develop advanced industries", "Invest in machines, electronics and research.")
                    .pay(10, 20).does(&[Plant(Good::Electronics, 2), Plant(Good::Machinery, 1), Science(80)]).mark("chn_upmarket").then("copy", 800, 1200),
                choose("Invest in the interior", "Share the wealth of the coast with poorer provinces.")
                    .pay(5, 18).does(&[People(Folk::Farmers, 7), Unrest(-4), Legit(3)]).then("copy", 800, 1200),
            ]),
        step("copy", "Copying Foreign Products", "gear",
            "French and Japanese companies complain that Chinese firms copy their products, from handbags to locomotives. Some Chinese inventors now also ask for better protection. The trade ministry wants clear rules.",
            &[
                choose("Enforce patent law", "Protect inventions and improve relations with trading partners.")
                    .pay(15, 0).does(&[With("JPN", 6), With("FRA", 5), With("USA", 5), Science(40), Mood(Of::Professionals, 5)]),
                choose("Buy foreign companies", "Acquire technology legally, with a risk of political resistance.")
                    .pay(5, 20).odds(58, Abroad, &[(Did("chn_upmarket"), 10, "your firms can use the technology")], &[Plant(Good::Machinery, 2), Science(60)], &[With("DEU", -6), With("USA", -6), Now(Prestige, -2)]),
                choose("Tolerate copying", "Help domestic industry and accept complaints from abroad.")
                    .does(&[Plant(Good::Vehicles, 1), With("JPN", -7), With("FRA", -5), With("USA", -5), Trust("DEU", -5)]),
            ]).echo(&[(Did("chn_joined"), "The World Trade Organization can now rule on such disputes.")]),
    ]),
    chain("chn_bowl", "Reform of State Industry", Nation("CHN"), &[], &[
        step("gate", "An Unprofitable Tractor Factory", "factory",
            "A tractor factory in the north-east employs forty thousand people and also runs hospitals and housing. It has almost no customers and survives on bank loans. The bank asks the government to act.",
            &[
                choose("Close the factory", "Pay each worker compensation and accept unrest.")
                    .pay(0, 15).does(&[Unrest(7), People(Folk::Workers, -8), For(Income, 14, 1800)]).mark("chn_closed").then("square", 300, 600),
                choose("Sell the smaller state firms", "Keep heavy industry under state control and let others buy the rest.")
                    .pay(20, 0).does(&[For(Income, 9, 1800), Unrest(3), Mood(Of::Business, 6)]).then("square", 400, 700),
                choose("Approve another loan", "Protect the jobs at a lasting cost to the budget.")
                    .does(&[People(Folk::Workers, 3), For(Income, -10, 1200), Loyal(2)]).then("square", 400, 700),
            ]),
        step("square", "Protest by Former Workers", "medal",
            "Several thousand former workers are sitting outside a provincial government building. They demand the pensions that they were promised. Many of them once received medals for their work.",
            &[
                choose("Pay the pensions in full", "Keep the promise at a considerable cost.")
                    .pay(0, 18).does(&[People(Folk::Workers, 9), Unrest(-7), Legit(5)]).mark("chn_pensions").then("net", 700, 1100),
                choose("Send a senior official", "Listen to the workers and negotiate a solution.")
                    .odds(60, Home, &[(Happy(Of::Labour, 50), 8, "workers still hope for an answer")], &[Unrest(-6), Legit(4)], &[Unrest(6), Loyal(-3)]).then("net", 700, 1100),
                choose("Arrest the leaders", "End the protest by force and promises, and lose public trust.")
                    .does(&[Unrest(-3), Legit(-5), People(Folk::Workers, -6), Mood(Of::Civic, -6)]).then("net", 700, 1100),
            ]),
        step("net", "Social Security after Reform", "heart",
            "State firms once provided hospitals, pensions and schools. Without them, an illness can cost a family a year's income. People save instead of spending, which slows domestic demand.",
            &[
                choose("Create public health insurance", "Offer basic cover to eight hundred million people.")
                    .pay(10, 25).does(&[People(Folk::Farmers, 9), People(Folk::Workers, 6), For(Income, 8, 2000), Legit(5)]),
                choose("Let each province decide", "Test different systems, with uneven results.")
                    .odds(50, Desk, &[(Did("chn_pensions"), 10, "earlier promises were kept")], &[For(Income, 8, 1500), Now(Administration, 1)], &[Legit(-4), People(Folk::Precarious, -5)]),
                choose("Encourage private saving", "Avoid public spending and leave the poor without protection.")
                    .does(&[For(Income, 4, 1000), People(Folk::Precarious, -5)]),
            ]).echo(&[(Did("chn_closed"), "A shopping street now stands on the site of the former tractor factory.")]),
    ]),
    chain("chn_floating", "Migrant Workers in China", Nation("CHN"), &[Over(G::Course, 2)], &[
        step("station", "Workers without City Rights", "people",
            "About a hundred million people from the countryside work in the cities. Their registration papers still tie them to their villages, so they have no right to housing or schools there. Many see their children only once a year.",
            &[
                choose("Grant equal rights in the cities", "Abolish the old registration system, against resistance from mayors.")
                    .pay(25, 12).odds(55, Desk, &[], &[People(Folk::Precarious, 11), For(Income, 14, 2200), Legit(5)], &[Unrest(6), People(Folk::Clerks, -6)]).mark("chn_papers").then("school", 700, 1100),
                choose("Begin with small towns", "Reform the system step by step.")
                    .pay(10, 0).does(&[People(Folk::Precarious, 5), For(Income, 6, 1800)]).then("school", 700, 1100),
                choose("Keep the registration system", "Maintain control over migration at the expense of the workers.")
                    .does(&[Mood(Of::Security, 5), People(Folk::Precarious, -6), Loyal(3)]).then("school", 700, 1100),
            ]),
        step("school", "An Unlicensed School", "graduation",
            "A teacher runs a school for sixty migrant children in a container beside a building site. She has no licence. The district wants to close it for safety reasons.",
            &[
                choose("License her and build a school", "Fund proper classrooms for the children of migrant workers.")
                    .pay(5, 12).does(&[Science(50), People(Folk::Precarious, 8), Legit(4)]).then("village", 800, 1200),
                choose("Tolerate the school", "Let it continue without support or legal status.")
                    .does(&[People(Folk::Precarious, 1), Now(Administration, -1)]).then("village", 800, 1200),
                choose("Close the school", "Enforce the rules and leave the children without lessons.")
                    .does(&[People(Folk::Precarious, -8), Mood(Of::Civic, -8), Loyal(1)]).then("village", 700, 1100),
            ]),
        step("village", "Farmland Sold to Developers", "tractor",
            "A village mayor has sold collective farmland to a developer without the consent of the farmers. They have blocked the road with a plough. Similar disputes are reported in many provinces.",
            &[
                choose("Give farmers secure land rights", "Grant them titles for seventy years, against local officials.")
                    .pay(20, 0).does(&[Mood(Of::Farmers, 11), Loyal(-5), Now(FoodCapacity, 5), Legit(4)]),
                choose("Prosecute corrupt mayors", "Set an example and risk conflict within the party.")
                    .odds(65, Desk, &[(Did("chn_papers"), 6, "people depend less on local officials")], &[Legit(6), Unrest(-5)], &[Loyal(-6), Unrest(3)]),
                choose("Let villages vote on sales", "Give residents control over their land, at the cost of slower building.")
                    .only(VOTE).pay(10, 0).does(&[Mood(Of::Farmers, 9), Votes(6), Legit(4), For(Income, -4, 900)]),
                choose("Open petition offices", "Receive complaints without changing the law.")
                    .only(CLOSED).pay(5, 3).odds(56, Desk, &[], &[Unrest(-6), Legit(4)], &[Unrest(4), Loyal(-2)]),
                choose("Support the developers", "Promote growth at the expense of the farmers.")
                    .does(&[For(Income, 12, 1500), Mood(Of::Farmers, -10), Unrest(6)]),
            ]),
    ]),
    chain("chn_strait", "China and Taiwan", Nation("CHN"), &[Over(G::Course, 3), Peace], &[
        step("flight", "Direct Flights to Taiwan", "airplane",
            "Taiwanese firms have invested heavily on the mainland, but there are no direct flights. An airline asks for permission to open a route. Both governments see the question as politically sensitive.",
            &[
                choose("Allow flights without conditions", "Improve contacts and avoid any political statement.")
                    .pay(15, 0).does(&[Land("TWN", 8, 4), Heat(At::Taiwan, -12), Mood(Of::Business, 6), Mood(Of::Security, -4), With("USA", 3)]).mark("chn_flights").then("poll", 700, 1200),
                choose("Demand a political formula", "Allow flights only if Taiwan accepts that there is one China.")
                    .odds(42, Abroad, &[], &[Land("TWN", 6, 2), Heat(At::Taiwan, -8), Now(Prestige, 4)], &[Heat(At::Taiwan, 6), Land("TWN", -3, 0)]).then("poll", 700, 1200),
                choose("Refuse permission", "Avoid closer contact until political questions are settled.")
                    .does(&[Loyal(3), Mood(Of::Security, 3), Heat(At::Taiwan, 3)]).then("poll", 700, 1200),
            ]),
        step("poll", "An Election in Taiwan", "megaphone",
            "A candidate in Taiwan's election speaks openly about independence. The admirals propose military exercises near the island. A senior diplomat warns that earlier exercises helped such candidates.",
            &[
                choose("Make no public comment", "Order restraint for six weeks, although the generals disapprove.")
                    .does(&[Heat(At::Taiwan, -8), Land("TWN", 4, 2), Mood(Of::Security, -5), Loyal(-3)]).then("table", 800, 1300),
                choose("Hold naval exercises", "Demonstrate strength and risk a dangerous reaction.")
                    .odds(40, Force, &[], &[Loyal(6), Now(Prestige, 3), Heat(At::Taiwan, 10)], &[Heat(At::Taiwan, 18), Land("TWN", -8, -4), With("USA", -8), With("JPN", -8)]).then("table", 800, 1300),
                choose("Invite the opposition", "Build contacts with Taiwanese politicians who favour closer relations.")
                    .pay(15, 0).odds(58, Abroad, &[(Did("chn_flights"), 12, "direct flights connect families")], &[Land("TWN", 8, 0), Heat(At::Taiwan, -6)], &[Land("TWN", -4, 0)]).then("table", 800, 1300),
            ]),
        step("table", "Long-Term Relations with Taiwan", "handshake",
            "A diplomat who has worked on Taiwan for decades is about to retire. He advises you to secure peace even if the political dispute cannot be solved. The generals prefer to strengthen the armed forces.",
            &[
                choose("Offer a peace agreement", "Rule out force for fifty years without settling the final status.")
                    .pay(35, 0).odds(40, Abroad, &[(Did("chn_flights"), 15, "both sides benefit from contact"), (Cool(At::Taiwan, 40), 8, "the strait is calm")], &[Heat(At::Taiwan, -30), Now(Tension, -6), Now(Prestige, 10), Loyal(-4), With("USA", 8)], &[Loyal(-6), Now(Prestige, -3)]),
                choose("Expand trade", "Make a conflict too costly for both sides.")
                    .pay(10, 8).does(&[Land("TWN", 6, 3), For(Income, 10, 1600), Heat(At::Taiwan, -6)]),
                choose("Expand the navy", "Prepare for a conflict and increase tension in the region.")
                    .pay(0, 22).does(&[Now(Navy, 6), Heat(At::Taiwan, 8), With("JPN", -5), Now(Tension, 2)]),
                choose("Take no new initiative", "Leave relations as they are.")
                    .does(&[Loyal(2)]),
            ]),
    ]),
    chain("chn_grey", "China's Ageing Population", Nation("CHN"), &[Over(G::Course, 10)], &[
        step("child", "The One-Child Policy", "people",
            "For about twenty years, most Chinese families have been allowed only one child. Demographers warn that too few workers will have to support a growing number of old people. They recommend a change.",
            &[
                choose("End the one-child policy", "Let families decide, although the birth control officials object.")
                    .pay(25, 0).does(&[People(Folk::Clerks, 7), Legit(6), Mood(Of::CivilService, -7)]).mark("chn_children").then("robots", 900, 1400),
                choose("Allow a second child on request", "Relax the rule and keep the permit system.")
                    .does(&[People(Folk::Clerks, 2), Loyal(2)]).then("robots", 900, 1400),
                choose("Raise pensions first", "Help the elderly now without changing the policy.")
                    .pay(0, 22).does(&[People(Folk::Pensioners, 11), Legit(3)]).then("robots", 900, 1400),
            ]),
        step("robots", "Robots in the Factories", "gear",
            "A factory in Dongguan has replaced nine out of ten workers with robots. This could solve the shortage of labour but also cause unemployment. Provincial officials ask for a national policy.",
            &[
                choose("Lead the world in robotics", "Invest in automation and research, with a risk of unrest.")
                    .pay(10, 22).odds(60, Desk, &[(Did("chn_upmarket"), 15, "advanced industries already exist")], &[Plant(Good::Machinery, 3), Science(100), For(Income, 14, 2000)], &[Unrest(5), Now(Cash, -8)]),
                choose("Build factories abroad", "Invest in South-East Asia and Africa, where wages are lower.")
                    .pay(15, 20).does(&[Region("southeast_asia", 5), Region("africa", 5), With("IND", -5), With("USA", -4)]),
                choose("Slow down automation", "Protect jobs and accept lower growth.")
                    .does(&[People(Folk::Workers, 6), For(Income, -8, 1200), Mood(Of::Labour, 5)]),
            ]).echo(&[(Did("chn_children"), "The birth rate has risen slightly since the one-child policy ended.")]),
    ]),
    // ---- Japan -------------------------------------------------------------------
    chain("jpn_banks", "Japan's Banking Crisis", Nation("JPN"), &[], &[
        step("ledger", "Hidden Bank Losses", "bank",
            "Japanese banks still value property at the high prices of 1989. An honest account would show that several of them are insolvent. Until the losses are recognised, the banks cannot lend properly.",
            &[
                choose("Reveal the losses", "Accept a painful crisis now and rebuild the banks with public money.")
                    .pay(20, 30).does(&[Now(Approval, -4), Mood(Of::Business, -8), For(Income, 20, 2200), Legit(4)]).mark("jpn_honest").then("street", 600, 1000),
                choose("Merge weak and strong banks", "Avoid failures, with a risk that the strong banks become weak.")
                    .pay(10, 12).odds(50, Desk, &[], &[For(Income, 12, 1800)], &[For(Income, -6, 1200), Mood(Of::Business, -4)]).then("street", 600, 1000),
                choose("Wait for prices to recover", "Delay the crisis and prolong weak growth.")
                    .does(&[For(Income, -8, 1200), Now(EliteSupport, 4)]).then("street", 600, 1000),
            ]),
        step("street", "Falling Prices", "buildings",
            "Prices in Japan are falling year after year. Consumers delay purchases, and shops in provincial towns are closing. Economists disagree on how to restore demand.",
            &[
                choose("Expand the money supply", "Ask the central bank to act until prices rise again.")
                    .pay(15, 0).odds(52, Home, &[(Did("jpn_honest"), 15, "sound banks can lend again")], &[For(Income, 14, 1800), Now(Approval, 3)], &[People(Folk::Pensioners, -6), For(Income, -4, 900)]).then("youth", 700, 1100),
                choose("Fund public works", "Create jobs with bridges and roads, some of them little used.")
                    .pay(0, 28).does(&[Mood(Of::Labour, 6), Votes(6), For(Income, 6, 800), Plant(Good::Steel, 1)]).then("youth", 700, 1100),
                choose("Call an election", "Ask voters for a mandate for economic reform.")
                    .only(VOTE).pay(20, 2).odds(50, Circle, &[], &[Votes(12), Now(LegislativeSupport, 6), Legit(3)], &[Votes(-10), Now(LegislativeSupport, -5)]).then("youth", 700, 1100),
                choose("Fix prices by decree", "Stop the fall by force, at the expense of trade and business.")
                    .only(CLOSED).does(&[For(Income, -7, 900), Mood(Of::Business, -7), Loyal(3)]).then("youth", 700, 1100),
                choose("Wait for recovery", "Avoid risks and accept further decline.")
                    .does(&[For(Income, -6, 900), Legit(-2)]).then("youth", 700, 1100),
            ]),
        step("youth", "Insecure Work for the Young", "briefcase",
            "Older employees have secure jobs for life, while many young people receive short contracts and low pay. University graduates sort parcels at night. A popular novel has brought the problem to public attention.",
            &[
                choose("Require equal pay", "Give temporary workers the same rights, although employers object.")
                    .pay(20, 0).does(&[People(Folk::Precarious, 9), People(Folk::Students, 6), Mood(Of::Business, -6), Legit(4)]),
                choose("Support new companies", "Offer capital to founders and accept that some will fail.")
                    .pay(5, 12).odds(50, Luck, &[(Did("jpn_honest"), 10, "healthy banks can provide capital")], &[Plant(Good::Electronics, 2), Science(80)], &[Now(Cash, -3)]),
                choose("Keep the present system", "Protect older employees and disappoint the young.")
                    .does(&[People(Folk::Students, -8), Now(EliteSupport, 3)]),
            ]),
    ]),
    chain("jpn_article", "Japan's Peace Constitution", Nation("JPN"), &[Over(G::Course, 1)], &[
        step("tanker", "Request for Naval Support", "anchor",
            "Japan's constitution renounces war, but the country has a large self-defence fleet. An ally asks for tankers to support a mission far from home. Lawyers disagree on whether this is allowed.",
            &[
                choose("Send the tankers", "Support the alliance with a mission limited to refuelling.")
                    .pay(15, 5).does(&[With("USA", 9), With("CHN", -5), Now(Prestige, 3), Mood(Of::Civic, -6)]).mark("jpn_sent").then("text", 800, 1300),
                choose("Send doctors and engineers", "Provide civilian aid in place of military support.")
                    .pay(5, 10).does(&[Now(Prestige, 4), With("all", 1), With("USA", -2)]).then("text", 800, 1300),
                choose("Decline the request", "Respect the constitution and disappoint Washington.")
                    .does(&[With("USA", -6), With("CHN", 3), Mood(Of::Civic, 6)]).then("text", 800, 1300),
            ]),
        step("text", "Changing the Constitution", "scroll",
            "The constitution has not been changed for more than fifty years. Your party wants to recognise the armed forces openly. Large groups demonstrate for and against the plan outside parliament.",
            &[
                choose("Hold a referendum", "Seek a clear mandate and risk a serious political defeat.")
                    .pay(35, 3).odds(36, Circle, &[(Over(G::Tension, 40), 14, "voters fear international tension"), (Hot(At::Korea, 55), 10, "the public fears North Korean missiles")], &[Now(Readiness, 8), Now(Navy, 5), With("CHN", -14), With("PRK", -8), With("USA", 6)], &[Votes(-12), Now(Approval, -4)]).then("isle", 800, 1200),
                choose("Reinterpret the text", "Expand the role of the forces without a public vote.")
                    .pay(15, 0).does(&[Now(Readiness, 5), Legit(-4), With("USA", 5), With("CHN", -7), Mood(Of::Civic, -7)]).then("isle", 800, 1200),
                choose("Leave it unchanged", "Keep the peace clause and reassure neighbouring countries.")
                    .does(&[Mood(Of::Civic, 9), Legit(4), With("CHN", 4), Mood(Of::Security, -5)]).then("isle", 800, 1200),
            ]),
        step("isle", "Disputed Islands", "flag",
            "Several governments claim a group of uninhabited islands in the East China Sea. Six foreign fishing crews have landed there after a storm. Nationalists on all sides demand a firm response.",
            &[
                choose("Send the crews home", "Resolve the incident quickly and avoid publicity.")
                    .does(&[With("CHN", 6), Votes(-6), Heat(At::SouthChinaSea, -4)]),
                choose("Prosecute them for trespass", "Assert Japan's claim and risk a dispute with China.")
                    .odds(48, Abroad, &[(Did("jpn_sent"), 12, "support from Washington")], &[Votes(8), Now(Prestige, 4), With("CHN", -8)], &[With("CHN", -14), For(Income, -8, 500), Now(Tension, 2)]),
                choose("Agree on shared fishing", "Set aside the question of ownership and divide the catch.")
                    .pay(20, 0).odds(50, Abroad, &[(Likes("CHN", 10), 12, "good relations with Beijing")], &[With("CHN", 12), Now(Prestige, 4), Now(Tension, -3)], &[Votes(-5)]),
            ]),
    ]),
    chain("jpn_island", "Japan's Energy Supply", Nation("JPN"), &[Over(G::Course, 1)], &[
        step("tank", "Dependence on Imported Oil", "drop",
            "Japan imports almost all of its oil, most of it through two narrow straits. A conflict there could stop the economy. The energy ministry asks for a long-term strategy.",
            &[
                choose("Build more nuclear reactors", "Produce power at home, despite the risk of earthquakes.")
                    .pay(20, 30).does(&[Now(EnergyCapacity, 12), Mood(Of::Civic, -7)]).mark("jpn_reactors").then("wave", 900, 1600),
                choose("Buy shares in foreign oilfields", "Secure supplies from Russia and the Gulf.")
                    .pay(10, 18).does(&[Now(EnergyCapacity, 6), With("RUS", 5), With("IRN", 5), With("SAU", 3)]).then("wave", 900, 1600),
                choose("Invest in energy saving", "Reduce demand with better technology and public cooperation.")
                    .pay(5, 8).odds(68, Home, &[], &[Now(EnergyCapacity, 7), Science(50), Mood(Of::Civic, 5)], &[Now(EnergyCapacity, 2), Now(Approval, -2)]).mark("jpn_thrift").then("wave", 900, 1600),
                choose("Rely on the present supply", "Avoid new costs and accept the risk.")
                    .does(&[Mood(Of::Business, 2), Now(EnergyCapacity, -3)]).then("wave", 900, 1600),
            ]),
        step("wave", "Warning of a Tsunami", "waves",
            "A seismologist has found evidence that a great wave once reached four kilometres inland. A town, a school and a power station now stand in the area. She recommends better protection.",
            &[
                choose("Strengthen the coastal defences", "Raise sea walls and move emergency pumps to higher ground.")
                    .pay(5, 18).does(&[Legit(3), Now(Administration, 1), Mood(Of::Professionals, 4)]).mark("jpn_walls").then("day", 500, 1200),
                choose("Hold evacuation drills", "Teach schoolchildren and residents where to find safety.")
                    .pay(5, 2).does(&[Legit(2)]).mark("jpn_drills").then("day", 500, 1200),
                choose("Ask for a second opinion", "Delay the work and avoid costs for business.")
                    .does(&[Mood(Of::Business, 3)]).then("day", 500, 1200),
            ]),
        step("day", "A Major Earthquake", "warning",
            "A powerful earthquake has struck off the coast, and the sea has drawn back from the harbour. A tsunami may arrive within minutes. The emergency services are waiting for your orders.",
            &[
                choose("Evacuate the whole coast", "Sound every siren and move people to higher ground.")
                    .odds(48, Desk, &[(Did("jpn_drills"), 25, "residents have practised the route"), (Did("jpn_walls"), 15, "stronger sea walls gain time")], &[Legit(9), Now(Approval, 5), Now(Cash, -12), With("all", 1)], &[Legit(-6), Now(Cash, -25), Now(Approval, -4), Now(EnergyCapacity, -8)]),
                choose("Accept foreign help", "Request rescue teams and supplies from neighbouring countries.")
                    .pay(5, 0).does(&[Now(Cash, -15), With("CHN", 7), With("USA", 7), With("RUS", 5), Legit(4)]),
                choose("Use only Japanese forces", "Send a hundred thousand soldiers to the disaster area.")
                    .does(&[Now(Cash, -18), Mood(Of::Security, 9), Legit(2)]),
            ]).echo(&[(Did("jpn_reactors"), "The earthquake has also put the safety systems of the coastal reactors to the test.")]),
    ]).driven(&[(Dear(Good::Oil, 112), 8), (Hot(At::Gulf, 50), 6)]),
    chain("jpn_cradle", "Japan's Falling Population", Nation("JPN"), &[Over(G::Course, 9)], &[
        step("dolls", "A Village without Children", "house",
            "A mountain village has had no schoolchildren for eleven years. Many other places are losing their young people. The government must decide how to respond to the falling birth rate.",
            &[
                choose("Support young families", "Fund childcare and housing and limit working hours.")
                    .pay(10, 25).odds(50, Home, &[], &[People(Folk::Clerks, 9), Mood(Of::Civic, 6), For(PublicMood, 3, 1800)], &[People(Folk::Clerks, 3)]).then("nurse", 800, 1200),
                choose("Admit foreign workers", "Bring in nurses, welders and farm workers, although some voters object.")
                    .pay(20, 0).does(&[For(Income, 14, 2200), Mood(Of::Business, 8), Votes(-7), Region("southeast_asia", 4)]).mark("jpn_open").then("nurse", 800, 1200),
                choose("Adapt to a smaller population", "Plan for decline and accept slower growth.")
                    .does(&[For(Income, -6, 1800), Legit(2), Mood(Of::Civic, 2)]).then("nurse", 800, 1200),
            ]),
        step("nurse", "Robots in a Care Home", "cpu",
            "A care home in Nagoya uses robot animals to comfort its residents. Staff are in short supply, and the number of elderly people is growing. The health ministry asks where to invest.",
            &[
                choose("Develop care robots", "Create a new export industry and ease the shortage of staff.")
                    .pay(5, 18).odds(62, Desk, &[(Over(G::Science, 30), 8, "leading research institutes")], &[Plant(Good::Electronics, 2), Plant(Good::Machinery, 1), Science(80), Now(Prestige, 4)], &[Now(Cash, -5), People(Folk::Pensioners, -4)]),
                choose("Raise the pay of care workers", "Attract more staff at a high cost.")
                    .pay(5, 22).does(&[People(Folk::Pensioners, 10), Mood(Of::Labour, 6), Votes(6)]),
                choose("Visit the care home", "Show personal interest without changing policy.")
                    .does(&[Now(Approval, 2)]),
            ]).echo(&[(Did("jpn_open"), "Many of the nurses in the home come from Vietnam.")]),
    ]),
    // ---- India -------------------------------------------------------------------
    chain("ind_monsoon", "Indian Agriculture", Nation("IND"), &[], &[
        step("cloud", "Waiting for the Monsoon", "drop",
            "Six hundred million Indians depend on farming, and most fields rely on rain. The forecast promises an average monsoon, but many districts may receive too little. The farm minister asks for precautions.",
            &[
                choose("Build wells and small dams", "Pay rural workers to store water in a million ponds.")
                    .pay(10, 20).does(&[Mood(Of::Farmers, 9), People(Folk::Precarious, 8), Now(FoodCapacity, 6)]).mark("ind_ponds").then("dry", 500, 900),
                choose("Provide free power for pumps", "Win support among farmers while groundwater levels fall.")
                    .does(&[Mood(Of::Farmers, 8), Votes(8), Now(EnergyCapacity, -5), Now(FoodCapacity, 3)]).mark("ind_pumps").then("dry", 500, 900),
                choose("Rely on grain reserves", "Use existing stocks, part of which may be lost to poor storage.")
                    .odds(60, Desk, &[], &[Now(FoodCapacity, 3)], &[Now(Cash, -6), Now(FoodCapacity, -2)]).then("dry", 500, 900),
            ]),
        step("dry", "Farmers in Debt", "book",
            "The monsoon has failed. Cotton farmers owe moneylenders more than their land is worth, and some have taken their own lives. Their families ask the government for help.",
            &[
                choose("Cancel small farmers' debts", "Give immediate relief at the expense of the budget and the banks.")
                    .pay(10, 28).does(&[Mood(Of::Farmers, 13), Votes(12), Mood(Of::Business, -7), Legit(4)]).then("seed", 700, 1100),
                choose("Introduce crop insurance", "Pay farmers when the rains fail.")
                    .pay(10, 10).odds(55, Desk, &[(Did("ind_ponds"), 10, "officials work in every village")], &[Mood(Of::Farmers, 9), Now(Administration, 1)], &[Mood(Of::Farmers, -5), Legit(-3)]).then("seed", 700, 1100),
                choose("Compensate the widows", "Offer a small payment without solving the wider problem.")
                    .pay(0, 3).does(&[Legit(-1), Mood(Of::Farmers, -3)]).then("seed", 700, 1100),
                choose("Refer them to the states", "Decline responsibility under the constitution.")
                    .does(&[Legit(-5), Mood(Of::Farmers, -8), Unrest(4)]).then("seed", 600, 1000),
            ]),
        step("seed", "Genetically Modified Cotton", "flask",
            "A foreign company offers cotton that resists insects and gives higher yields. Farmers must buy new seed every year. Scientists, farmers and environmental groups disagree on its approval.",
            &[
                choose("Approve the seed", "Increase yields and accept dependence on the company.")
                    .does(&[Now(FoodCapacity, 6), For(Income, 8, 1600), Mood(Of::Civic, -6), With("USA", 3)]),
                choose("Develop Indian varieties", "Fund public research and give the seed away.")
                    .pay(5, 14).odds(54, Desk, &[(Over(G::Science, 20), 8, "strong research institutes")], &[Now(FoodCapacity, 11), Science(60), Now(Prestige, 5), Mood(Of::Farmers, 6)], &[Now(FoodCapacity, 2)]),
                choose("Ban it for now", "Satisfy critics, although farmers may buy the seed illegally.")
                    .does(&[Mood(Of::Civic, 6), Mood(Of::Farmers, -4), Now(Administration, -1)]),
            ]).echo(&[(Did("ind_pumps"), "Groundwater in Punjab continues to fall because electricity for pumps is still free.")]),
    ]),
    chain("ind_grid", "India's Power Supply", Nation("IND"), &[], &[
        step("hook", "Stolen Electricity", "lightning",
            "About a third of India's electricity is lost or stolen before it is paid for. Factories and even politicians are among those with illegal connections. The power companies cannot afford new investment.",
            &[
                choose("Install meters for everyone", "Collect payment without exceptions, against strong resistance.")
                    .pay(20, 8).odds(52, Desk, &[(Over(G::Approval, 55), 6, "high public support")], &[Now(EnergyCapacity, 9), Now(Cash, 12), Legit(4)], &[Unrest(6), Votes(-7)]).mark("ind_meters").then("dark", 600, 1000),
                choose("Build more power stations", "Increase supply without stopping the losses.")
                    .pay(5, 25).does(&[Now(EnergyCapacity, 9), Plant(Good::Coal, 1), Mood(Of::Civic, -3)]).then("dark", 600, 1000),
                choose("Tolerate the theft", "Avoid losing votes while the shortage grows.")
                    .does(&[Votes(4), Now(EnergyCapacity, -4)]).then("dark", 600, 1000),
            ]),
        step("dark", "A Nationwide Blackout", "warning",
            "A failure in the power grid has spread to eleven states. Trains have stopped, and miners are trapped underground. The government must restore supply and prevent another breakdown.",
            &[
                choose("Create a national control centre", "Place the whole grid under a single authority.")
                    .pay(15, 15).odds(60, Desk, &[(Did("ind_meters"), 12, "meters show actual consumption")], &[Now(EnergyCapacity, 8), Now(Administration, 2)], &[Now(EnergyCapacity, 2), Now(Approval, -2)]).then("lamp", 700, 1100),
                choose("Dismiss three officials", "Satisfy public anger without improving the grid.")
                    .does(&[Now(Approval, 1), Mood(Of::CivilService, -7)]).then("lamp", 700, 1100),
                choose("Call the chief ministers together", "Seek a joint agreement with all the states.")
                    .only(VOTE).pay(20, 0).odds(54, Circle, &[], &[Now(EnergyCapacity, 7), Now(LegislativeSupport, 6), Legit(3)], &[Votes(-5)]).then("lamp", 700, 1100),
                choose("Give the army control", "Restore order quickly, although civil servants object.")
                    .only(CLOSED).does(&[Now(EnergyCapacity, 5), Mood(Of::Security, 5), Mood(Of::CivilService, -6), Legit(-2)]).then("lamp", 700, 1100),
                choose("Admit private operators", "Attract investment and accept higher prices.")
                    .pay(10, 0).does(&[Now(EnergyCapacity, 7), Mood(Of::Business, 7), People(Folk::Precarious, -5)]).then("lamp", 700, 1100),
            ]),
        step("lamp", "Villages without Electricity", "house",
            "Eighty thousand Indian villages have no electricity. A grandmother from Rajasthan has trained forty women to build solar lamps. She asks for help to expand the project.",
            &[
                choose("Train forty thousand women", "Fund a school and workshops for solar technology.")
                    .pay(5, 10).does(&[Now(EnergyCapacity, 5), People(Folk::Farmers, 9), Now(Prestige, 4), Legit(4)]),
                choose("Connect every village", "Extend the national grid at a high cost.")
                    .pay(5, 25).does(&[Now(EnergyCapacity, 6), People(Folk::Farmers, 8), Votes(8)]),
                choose("Honour her with a prize", "Recognise her work without funding it.")
                    .does(&[Now(Approval, 1)]),
            ]),
    ]).driven(&[(Under(G::Energy, 95), 8)]),
    chain("ind_valley", "India, Pakistan and Kashmir", Nation("IND"), &[Over(G::Course, 1), Peace], &[
        step("bus", "A Bus Service across Kashmir", "path",
            "India and Pakistan both claim Kashmir, which has been divided for about fifty years. Many families have not met since 1947. A bus service across the ceasefire line could reunite them.",
            &[
                choose("Start the bus service", "Allow visits despite the concerns of the security services.")
                    .pay(20, 0).odds(62, Abroad, &[(Cool(At::Kashmir, 50), 10, "the ceasefire line is calm")], &[Heat(At::Kashmir, -15), Land("PAK", 5, 4), Now(Prestige, 5), Legit(3)], &[Heat(At::Kashmir, 6), Votes(-6)]).mark("ind_bus").then("night", 500, 900),
                choose("Demand an end to violence first", "Put security before closer contact, as the generals advise.")
                    .does(&[Mood(Of::Security, 5), Heat(At::Kashmir, 2)]).then("night", 500, 900),
                choose("Hold fair elections", "Give the people of the valley a genuine choice.")
                    .pay(20, 3).odds(55, Desk, &[], &[Legit(7), People(Folk::Minorities, 8), Heat(At::Kashmir, -8)], &[Unrest(5), Legit(-3)]).mark("ind_ballots").then("night", 500, 900),
            ]),
        step("night", "An Attack on a Barracks", "warning",
            "Armed men have attacked an Indian barracks. The public blames Pakistan, whose government denies any involvement. The chiefs of staff have prepared several military options.",
            &[
                choose("Present the evidence abroad", "Seek international support, although voters demand retaliation.")
                    .does(&[With("all", 2), Votes(-6), Mood(Of::Security, -5), Heat(At::Kashmir, -4), Now(Prestige, 3)]).then("glacier", 700, 1100),
                choose("Move the army to the border", "Increase the pressure at a high cost and risk of war.")
                    .pay(0, 20).does(&[Now(Readiness, 8), Heat(At::Kashmir, 18), Now(Tension, 4), Votes(6)]).then("glacier", 700, 1100),
                choose("Call the Pakistani leader", "Try to prevent an escalation through direct talks.")
                    .pay(15, 0).odds(54, Abroad, &[(Did("ind_bus"), 14, "the bus service has built trust")], &[Heat(At::Kashmir, -14), Land("PAK", 4, 3), Now(Tension, -3)], &[Votes(-7), Heat(At::Kashmir, 4)]).then("glacier", 700, 1100),
            ]),
        step("glacier", "Soldiers on the Glacier", "mountains",
            "Indian and Pakistani troops face each other on a glacier at six thousand metres. More of them die from the cold than in combat. The local commander asks whether the position is worth the cost.",
            &[
                choose("Agree on a joint withdrawal", "Remove both armies on the same day under shared supervision.")
                    .pay(30, 0).odds(46, Abroad, &[(Did("ind_bus"), 10, "earlier contacts built trust"), (Cool(At::Kashmir, 45), 10, "there has been no recent fighting")], &[Heat(At::Kashmir, -20), Now(Tension, -4), Now(Prestige, 8), Land("PAK", 6, 5)], &[Votes(-7), Mood(Of::Security, -6)]),
                choose("Improve supplies", "Provide better equipment and support for the soldiers.")
                    .pay(0, 5).does(&[Mood(Of::Security, 7), Now(Readiness, 3)]),
                choose("Hold the position", "Defend India's claim to the glacier.")
                    .does(&[Votes(3), Heat(At::Kashmir, 3)]),
            ]).echo(&[(Did("ind_ballots"), "Voters in the Kashmir valley now take part in open elections.")]),
    ]).driven(&[(Hot(At::Kashmir, 50), 10)]),
    chain("ind_shift", "India's Technology Industry", Nation("IND"), &[Over(G::Course, 2)], &[
        step("call", "Call Centres in Bangalore", "cpu",
            "Tens of thousands of young people in Bangalore work at night for customers in the United States. The industry is growing fast, but roads and cables cannot keep up. Companies ask for public investment.",
            &[
                choose("Build roads and data lines", "Help the industry to grow with better infrastructure.")
                    .pay(5, 18).does(&[Plant(Good::Services, 2), For(Income, 12, 1800), Mood(Of::Business, 7)]).mark("ind_road").then("lab", 700, 1100),
                choose("Tax the technology firms", "Raise revenue and discourage further investment.")
                    .does(&[Now(Cash, 14), Mood(Of::Business, -8), Plant(Good::Services, -1)]).then("lab", 700, 1100),
                choose("Promise a new road", "Seek votes with a project that has been delayed before.")
                    .only(VOTE).pay(0, 5).odds(45, Desk, &[], &[Votes(10), Plant(Good::Services, 1)], &[Votes(-8), Legit(-2)]).then("lab", 700, 1100),
                choose("Create a special economic zone", "Offer companies faster permits than the rest of the country.")
                    .only(CLOSED).pay(10, 6).does(&[For(Income, 11, 1600), Mood(Of::Business, 6), Legit(-2)]).then("lab", 700, 1100),
                choose("Do not intervene", "Let the industry grow without public support or rules.")
                    .does(&[For(Income, 6, 1400), Mood(Of::Professionals, 4)]).then("lab", 700, 1100),
            ]),
        step("lab", "Engineers Leave the Country", "briefcase",
            "India trains large numbers of engineers every year. Many of the best move to the United States after a publicly funded education. Domestic companies are beginning to develop their own software.",
            &[
                choose("Fund modern laboratories", "Offer good salaries and freedom in research.")
                    .pay(10, 20).does(&[Science(110), Mood(Of::Professionals, 9), Plant(Good::Pharma, 1)]).mark("ind_labs").then("card", 800, 1200),
                choose("Let them go and stay in touch", "Benefit from money, ideas and contacts sent home.")
                    .does(&[For(Income, 8, 1800), With("USA", 6), With("GBR", 3)]).then("card", 800, 1200),
                choose("Require five years of service", "Keep graduates in the country against their will.")
                    .does(&[Mood(Of::Professionals, -9), People(Folk::Students, -7), Now(Administration, 1)]).then("card", 700, 1100),
            ]),
        step("card", "A National Identity Number", "users",
            "An engineer proposes an identity number and fingerprint record for every citizen. It would help the poor to claim benefits. Lawyers warn that the state could misuse the data.",
            &[
                choose("Introduce it with strict limits", "Use the number for services and protect personal data.")
                    .pay(20, 15).odds(62, Desk, &[(Did("ind_labs"), 10, "skilled engineers stayed in India")], &[Now(Administration, 5), People(Folk::Precarious, 8), Legit(3)], &[Mood(Of::Civic, -9), Now(Administration, 1), Legit(-3)]),
                choose("Give the police access", "Improve security at the expense of civil rights.")
                    .pay(5, 15).does(&[Now(Administration, 4), Mood(Of::Security, 7), Mood(Of::Civic, -11), Legit(-4)]),
                choose("Reject the proposal", "Protect privacy while many poor people remain unregistered.")
                    .does(&[Mood(Of::Civic, 4), People(Folk::Precarious, -3)]),
            ]).echo(&[(Did("ind_road"), "The new road in Bangalore is finished and widely used.")]),
    ]),
    chain("ind_cities", "India's Growing Cities", Nation("IND"), &[Over(G::Course, 10)], &[
        step("tap", "No Running Water", "drop",
            "About ten million Indians move to the cities every year. New districts of Delhi depend on water from private tankers. Residents pay high prices to companies with political connections.",
            &[
                choose("Build pipes and sewers", "Provide clean water and toilets for poor districts.")
                    .pay(10, 28).does(&[People(Folk::Precarious, 11), For(PublicMood, 3, 1800), Legit(5)]).mark("ind_pipes").then("bench", 800, 1200),
                choose("Build a new city", "Attract investment and take farmland for construction.")
                    .pay(15, 30).odds(45, Desk, &[(Did("ind_meters"), 10, "utilities collect their payments")], &[For(Income, 18, 2000), Now(Prestige, 6)], &[Now(Cash, -10), Mood(Of::Farmers, -7)]).then("bench", 800, 1200),
                choose("Leave it to the cities", "Avoid the cost and accept growing discontent.")
                    .does(&[People(Folk::Precarious, -7), Unrest(4)]).then("bench", 700, 1100),
            ]),
        step("bench", "A Shortage of Jobs", "people",
            "Two million people have applied for three hundred jobs on the railway, including many university graduates. The economy is growing, but it creates too few secure jobs. The government must respond.",
            &[
                choose("Attract factories", "Create industrial jobs in clothing and electronics.")
                    .pay(20, 15).odds(55, Desk, &[(Over(G::Energy, 95), 10, "a reliable electricity supply")], &[Plant(Good::Consumer, 3), Plant(Good::Electronics, 1), People(Folk::Precarious, 7)], &[Unrest(5), Now(Cash, -4)]),
                choose("Guarantee a hundred days of work", "Pay anyone who asks to build roads, ponds and schools.")
                    .pay(5, 25).does(&[People(Folk::Precarious, 10), Votes(9), Now(FoodCapacity, 3), Mood(Of::Business, -4)]),
                choose("Raise the age limit for applicants", "Allow more attempts without creating jobs.")
                    .does(&[People(Folk::Students, -5), Votes(-3)]),
            ]).echo(&[(Did("ind_pipes"), "Many poor districts now have running water.")]),
    ]),
    // ---- Myanmar -----------------------------------------------------------------
    chain("mmr_borders", "Myanmar's Ethnic Regions", Nation("MMR"), &[], &[
        step("jade", "Ceasefires in the Hills", "handshake",
            "Seventeen armed groups in the border regions have signed ceasefires. They keep their weapons and control the trade in jade and timber. The government must decide whether to seek a lasting settlement.",
            &[
                choose("Negotiate a political settlement", "Offer schools in local languages and a share of revenue.")
                    .pay(25, 6).odds(44, Home, &[], &[Unrest(-8), Legit(8), People(Folk::Minorities, 12), Now(Prestige, 5)], &[Loyal(-6), Unrest(3)]).mark("mmr_pact").then("road", 600, 1000),
                choose("Keep the ceasefires", "Let officers and armed groups continue to profit.")
                    .does(&[For(Income, 10, 1200), Loyal(5), Legit(-3)]).then("road", 600, 1000),
                choose("Disarm the groups by force", "Begin with the smallest and accept renewed fighting.")
                    .does(&[Unrest(8), Now(Army, 2), People(Folk::Minorities, -10), Infamy(4), Mood(Of::Security, 6)]).mark("mmr_rifles").then("road", 500, 900),
            ]),
        step("road", "Opium in the Hills", "path",
            "Farmers in the hills grow opium poppies because other crops spoil before they reach a market. An agronomist has succeeded with pineapples. Without a road, they cannot be sold.",
            &[
                choose("Build a road", "Connect the region to markets, schools and public services.")
                    .pay(5, 22).does(&[Now(FoodCapacity, 6), People(Folk::Minorities, 8), With("CHN", 4), Unrest(-3)]).mark("mmr_road").then("river", 700, 1100),
                choose("Destroy the poppy fields", "Please foreign governments and leave farmers without income.")
                    .does(&[With("USA", 5), With("CHN", 3), People(Folk::Minorities, -9), Unrest(5)]).then("river", 700, 1100),
                choose("Let the valleys plan the road", "Elect local committees to choose the route.")
                    .only(VOTE).pay(8, 6).does(&[People(Folk::Minorities, 9), Votes(3), Now(FoodCapacity, 3)]).then("river", 700, 1100),
                choose("Assign the road to a colonel", "Finish it quickly and accept some corruption.")
                    .only(CLOSED).pay(0, 10).does(&[Loyal(5), Now(FoodCapacity, 4), Now(Administration, -1)]).then("river", 700, 1100),
                choose("Tax the drug trade", "Raise money for the army and damage the country's reputation.")
                    .does(&[For(Income, 14, 1000), Infamy(4), With("USA", -5), Loyal(4)]).then("river", 700, 1100),
            ]),
        step("river", "A Dam for Export", "waves",
            "A Chinese consortium wants to dam a river in the northern hills. Most of the electricity would go to China. Villages would be flooded, and local people oppose the project.",
            &[
                choose("Approve the dam", "Receive five billion dollars and risk unrest in the region.")
                    .pay(10, 0).does(&[Now(Cash, 60), With("CHN", 9), Unrest(8), People(Folk::Minorities, -8), Legit(-4)]),
                choose("Build smaller dams", "Supply Myanmar's own villages first.")
                    .pay(10, 18).odds(56, Desk, &[(Did("mmr_road"), 10, "the new road reaches the site")], &[Now(EnergyCapacity, 11), Legit(5)], &[Now(EnergyCapacity, 3)]),
                choose("Reject the project", "Protect the villages and disappoint Beijing.")
                    .does(&[With("CHN", -7), Legit(6), People(Folk::Minorities, 6)]),
            ]).echo(&[
                (Did("mmr_pact"), "Representatives from the hills now take part in the decision."),
                (Did("mmr_rifles"), "Communities in the hills no longer trust the government after the disarmament campaign."),
            ]),
    ]),
    chain("mmr_campus", "Students and Protest in Myanmar", Nation("MMR"), &[], &[
        step("grass", "The Closed Universities", "graduation",
            "The universities have been closed for much of the past decade because the government fears student protest. Many students have waited years for their final examinations. Teachers ask for permission to reopen.",
            &[
                choose("Reopen all universities", "Restore libraries and student unions, against the wishes of the generals.")
                    .pay(10, 5).does(&[People(Folk::Students, 12), Mood(Of::Civic, 8), Loyal(-6), Science(40), With("all", 1)]).mark("mmr_open").then("exam", 500, 900),
                choose("Move them outside the city", "Resume teaching where protests are easier to control.")
                    .pay(0, 10).does(&[People(Folk::Students, 3), Loyal(2)]).then("exam", 500, 900),
                choose("Offer courses by post", "Keep students apart at the expense of their education.")
                    .does(&[People(Folk::Students, -8), Loyal(4), Mood(Of::Professionals, -5)]).then("exam", 500, 900),
            ]),
        step("exam", "Protests over the Price of Rice", "fist",
            "The price of rice has doubled within a month. Thousands of people, led by monks, are protesting peacefully around the great pagoda. The ruling council fears that the movement will spread.",
            &[
                choose("Reverse the price rise", "Admit a mistake and accept the cost.")
                    .pay(0, 10).does(&[Unrest(-9), Legit(5), Loyal(-4), Mood(Of::Faith, 7)]).then("paper", 700, 1100),
                choose("Seek the abbot's forgiveness", "Show respect for the monks, although other generals object.")
                    .odds(50, Home, &[(Did("mmr_open"), 8, "students call for calm")], &[Unrest(-12), Legit(8), Mood(Of::Faith, 10)], &[Loyal(-9), Unrest(3)]).then("paper", 700, 1100),
                choose("Debate the crisis in parliament", "Let deputies discuss the causes and possible solutions.")
                    .only(VOTE).pay(10, 0).does(&[Legit(5), Votes(4), Unrest(-4)]).then("paper", 700, 1100),
                choose("Send ministers to the protest", "Listen to the people without police protection.")
                    .only(CLOSED).pay(5, 3).odds(58, Home, &[], &[Unrest(-9), Legit(6)], &[Loyal(-6)]).then("paper", 700, 1100),
                choose("Clear the streets by force", "End the protest with violence, as in 1988, and face condemnation.")
                    .does(&[Unrest(-4), Legit(-9), Mood(Of::Faith, -14), Infamy(10), With("all", -4), Loyal(4), Sanction("USA")]).mark("mmr_cleared").then("paper", 700, 1100),
            ]),
        step("paper", "Censorship of the Press", "newspaper",
            "The chief censor reports that banned news spreads through teashops faster than he can delete it. He proposes to suspend censorship for a week. The generals consider this dangerous.",
            &[
                choose("Suspend censorship", "Begin with one week and continue if it succeeds.")
                    .pay(15, 0).does(&[Mood(Of::Civic, 11), Legit(6), Loyal(-6), With("USA", 6), With("GBR", 6), Relief("USA")]),
                choose("Allow freedom on some subjects", "Lift controls on sport, food and gardening.")
                    .does(&[Mood(Of::Civic, 3), Legit(1)]),
                choose("Hire more censors", "Maintain control at the expense of public trust.")
                    .does(&[Loyal(4), Mood(Of::Civic, -6)]),
            ]).echo(&[(Did("mmr_cleared"), "People still avoid any mention of the night on which the protest was crushed.")]),
    ]),
    chain("mmr_gas", "Myanmar's Natural Gas", Nation("MMR"), &[Over(G::Course, 1)], &[
        step("find", "A Gas Field off the Coast", "fire",
            "A large gas field has been discovered off the coast of Arakan. China and India both want to buy the gas. Most people in Myanmar still have no electricity.",
            &[
                choose("Sell to China", "Receive quick payment and depend more on Beijing.")
                    .does(&[For(Income, 28, 1800), With("CHN", 10), With("IND", -6)]).mark("mmr_china").then("money", 700, 1100),
                choose("Sell to India", "Negotiate a longer agreement that includes a new port.")
                    .pay(10, 0).odds(60, Desk, &[(Likes("IND", 10), 10, "good relations with Delhi")], &[For(Income, 24, 1800), With("IND", 10), With("CHN", -5)], &[For(Income, 8, 1200), With("CHN", -5)]).then("money", 800, 1200),
                choose("Use the gas at home", "Build power stations for Myanmar's own homes.")
                    .pay(5, 30).does(&[Now(EnergyCapacity, 14), Legit(6), People(Folk::Farmers, 6)]).mark("mmr_lamps").then("money", 800, 1200),
            ]),
        step("money", "Corruption and Exchange Rates", "coins",
            "Gas revenue is recorded at the official exchange rate, which is far below the market rate. Powerful officers keep the difference. A young finance official has brought you evidence.",
            &[
                choose("Introduce a single rate", "End the abuse and risk conflict with the officers.")
                    .pay(20, 0).does(&[For(Income, 26, 2000), Loyal(-11), Legit(6), Now(Administration, 3)]).mark("mmr_rate").then("fish", 800, 1200),
                choose("Use part for schools and clinics", "Limit the abuse without punishing those responsible.")
                    .odds(52, Circle, &[], &[People(Folk::Farmers, 8), Legit(4), Loyal(-3)], &[Loyal(-6)]).then("fish", 800, 1200),
                choose("Transfer the official", "Protect the officers and suppress the evidence.")
                    .does(&[Loyal(7), Legit(-5), Now(Administration, -2)]).then("fish", 700, 1100),
            ]),
        step("fish", "The Pipeline and the Fishermen", "anchor",
            "The gas pipeline reaches the coast at a fishing village. Fishermen have lost part of their waters, and a promised school has not been built. A monk is teaching the children outdoors.",
            &[
                choose("Give the coast a share of revenue", "Guarantee the payment in the contract.")
                    .pay(10, 8).does(&[People(Folk::Minorities, 9), Unrest(-4), Now(Prestige, 3)]),
                choose("Build the school", "Keep the promise and support the monk's work.")
                    .pay(0, 3).does(&[Science(20), Mood(Of::Faith, 6), Now(Approval, 2)]),
                choose("Close the beach", "Protect the pipeline and exclude the villagers.")
                    .does(&[Unrest(4), Mood(Of::Security, 4), People(Folk::Minorities, -6)]),
            ]).echo(&[(Did("mmr_lamps"), "Homes along the coast now have electricity for the first time.")]),
    ]),
    chain("mmr_suits", "Myanmar's Path from Military Rule", Nation("MMR"), &[Over(G::Course, 7)], &[
        step("tailor", "A New Constitution", "crown",
            "The ruling council is considering a transfer to civilian government. A draft constitution protects the officers from prosecution and secures their influence. The council must decide how free the election should be.",
            &[
                choose("Hold a free election", "Accept any result, even if the army loses power.")
                    .pay(30, 5).odds(55, Home, &[(Did("mmr_open"), 8, "students trust your promise"), (Did("mmr_cleared"), -15, "the violent crackdown is remembered")], &[Legit(13), With("all", 4), Loyal(-9), Mood(Of::Civic, 12)], &[Loyal(-12), Unrest(6)]).mark("mmr_vote").then("seat", 700, 1100),
                choose("Reserve seats for the army", "Allow limited competition and keep military influence.")
                    .pay(10, 5).does(&[Legit(4), With("all", 1), Loyal(2), Mood(Of::Civic, -2)]).then("seat", 700, 1100),
                choose("Continue military rule", "Cancel the plan and disappoint those who want change.")
                    .does(&[Loyal(7), Legit(-6), Mood(Of::Civic, -7)]).then("seat", 700, 1100),
            ]),
        step("seat", "Foreign Investors Arrive", "buildings",
            "Foreign companies want to invest in telephones and tourism. Mobile telephones are still far too expensive for most people. The government must set the conditions.",
            &[
                choose("Hold an open tender", "Award licences fairly to two foreign companies.")
                    .pay(10, 5).odds(66, Desk, &[(Did("mmr_rate"), 14, "honest accounts and a single rate")], &[For(Income, 34, 1800), People(Folk::Farmers, 9), Science(40)], &[Now(Cash, 10), Mood(Of::Business, -5)]),
                choose("Prefer regional partners", "Work with familiar companies from neighbouring countries.")
                    .does(&[For(Income, 18, 1200), Region("southeast_asia", 3), With("CHN", 4)]),
                choose("Open the market slowly", "Limit change and avoid pressure on local firms.")
                    .does(&[Loyal(3), Legit(1)]),
            ]).echo(&[(Did("mmr_vote"), "Many of the new members of parliament are former political prisoners.")]),
    ]),
    // ---- North Korea -------------------------------------------------------------
    chain("prk_harvest", "North Korea after the Famine", Nation("PRK"), &[], &[
        step("bowl", "Malnourished Children", "grains",
            "The worst of the famine is over, but many children have not grown properly. A doctor from the north-east has measured the effects in her district. She asks for more food.",
            &[
                choose("Accept foreign aid and inspectors", "Receive more food and allow outsiders to check its use.")
                    .pay(10, 0).does(&[Now(FoodCapacity, 9), With("USA", 5), With("JPN", 4), Loyal(-5), People(Folk::Farmers, 6)]).mark("prk_aid").then("plot", 500, 900),
                choose("Ask only China for help", "Avoid inspections and accept a smaller supply.")
                    .odds(65, Abroad, &[(Likes("CHN", 20), 12, "good relations with Beijing")], &[Now(FoodCapacity, 6), With("CHN", 3)], &[Now(FoodCapacity, 1), People(Folk::Farmers, -5)]).then("plot", 500, 900),
                choose("Use the army's food stores", "Give a tenth to civilians, although the marshals object.")
                    .does(&[Now(FoodCapacity, 4), Mood(Of::Security, -9), Loyal(-6), Legit(6)]).then("plot", 500, 900),
                choose("Call for two meals a day", "Demand sacrifice instead of providing food.")
                    .does(&[Loyal(3), People(Folk::Farmers, -7), Legit(-4)]).then("plot", 500, 900),
            ]),
        step("plot", "Private Farm Plots", "tractor",
            "Farm families may cultivate thirty square metres of their own. These plots produce three times as much as the collective fields. Officials disagree on whether to allow more private farming.",
            &[
                choose("Let families farm more land", "Allow them to keep a third of the harvest.")
                    .pay(15, 0).odds(62, Home, &[], &[Now(FoodCapacity, 12), Mood(Of::Farmers, 11), Loyal(-4)], &[Now(FoodCapacity, 4), Loyal(-6)]).mark("prk_family").then("flood", 700, 1100),
                choose("Equip the collective farms", "Provide fertiliser and tractors at a high cost.")
                    .pay(5, 25).does(&[Now(FoodCapacity, 6), Plant(Good::Chemicals, 1), Loyal(2)]).then("flood", 700, 1100),
                choose("Reduce the private plots", "Enforce ideology at the expense of the harvest.")
                    .does(&[Loyal(5), Now(FoodCapacity, -4), Mood(Of::Farmers, -9)]).then("flood", 700, 1100),
            ]),
        step("flood", "Floods from Bare Hills", "mountains",
            "People cut down the trees on the hills for fuel during the famine. Heavy rain now washes soil and stones onto the fields. A forester asks for a national planting programme.",
            &[
                choose("Plant a billion trees", "Send schoolchildren and soldiers to restore the forests.")
                    .pay(10, 8).does(&[Now(FoodCapacity, 6), Legit(5), Now(Approval, 2)]),
                choose("Supply villages with coal", "Remove the need to cut wood for heating.")
                    .pay(0, 14).odds(64, Desk, &[(Did("prk_family"), 8, "families care for their own land")], &[Now(FoodCapacity, 5), Now(EnergyCapacity, 4), People(Folk::Farmers, 6)], &[Now(EnergyCapacity, 1)]),
                choose("Give the forester a medal", "Honour his work without expanding it.")
                    .does(&[Now(Approval, 1), Loyal(1)]),
            ]).echo(&[(Did("prk_aid"), "People still use the strong sacks in which foreign grain was delivered.")]),
    ]).driven(&[(Under(G::Food, 90), 12)]),
    chain("prk_market", "Private Trade in North Korea", Nation("PRK"), &[], &[
        step("tofu", "The Illegal Markets", "package",
            "When food rations stopped, many women began to sell goods to survive. Markets now operate near most railway stations, although they are illegal. Even police officers buy there.",
            &[
                choose("Legalise the markets", "Build stalls and collect a fee, against ideological objections.")
                    .does(&[For(Income, 24, 1800), People(Folk::Precarious, 9), Loyal(-5), Mood(Of::Business, 9)]).mark("prk_stalls").then("notes", 700, 1100),
                choose("Tolerate the markets", "Avoid a decision and lose control over trade.")
                    .does(&[For(Income, 10, 1400), Now(Administration, -1)]).then("notes", 700, 1100),
                choose("Let traders elect a council", "Give them responsibility for running the markets.")
                    .only(VOTE).pay(5, 0).does(&[For(Income, 18, 1600), Votes(5), People(Folk::Precarious, 7)]).then("notes", 700, 1100),
                choose("Collect an unofficial fee", "Raise money through the women's union without legal recognition.")
                    .only(CLOSED).pay(5, 0).does(&[For(Income, 16, 1600), Loyal(3), Legit(-2)]).then("notes", 700, 1100),
                choose("Restrict who may sell", "Allow only women over fifty, which raises prices.")
                    .does(&[Loyal(4), People(Folk::Precarious, -5), Now(Approval, -2)]).then("notes", 700, 1100),
            ]),
        step("notes", "A Currency Reform", "coins",
            "Some traders have become wealthy. The planning commission wants to issue new banknotes and limit how many old ones people may exchange. This would destroy most private savings.",
            &[
                choose("Replace the currency", "Remove private wealth and cause widespread anger.")
                    .does(&[Loyal(4), Unrest(11), Legit(-9), For(Income, -12, 900), Mood(Of::Business, -14)]).then("king", 800, 1200),
                choose("Introduce a tax", "Announce the rules in advance and collect regular payments.")
                    .pay(10, 0).odds(58, Desk, &[(Did("prk_stalls"), 14, "traders are already registered")], &[Now(Cash, 30), Now(Administration, 2)], &[Mood(Of::Business, -6), Unrest(3)]).then("king", 800, 1200),
                choose("Keep the present currency", "Protect savings, to the disappointment of the commission.")
                    .does(&[Loyal(-2), Now(Approval, 1), Mood(Of::Business, 4)]).then("king", 800, 1200),
            ]),
        step("king", "Private Business in Secret", "handshake",
            "A bus company belongs officially to the transport ministry, but a former market trader runs it. The service is reliable and profitable. Some officers want a share, while others want her arrested.",
            &[
                choose("Give her legal protection", "Allow taxpayers to own a business.")
                    .pay(20, 0).does(&[For(Income, 26, 1800), Mood(Of::Business, 11), Loyal(-6), Legit(5)]),
                choose("Make the army a partner", "Satisfy the officers at the expense of private profit.")
                    .does(&[Loyal(7), Mood(Of::Security, 7), For(Income, 8, 1200), Mood(Of::Business, -4)]),
                choose("Nationalise the company", "Restore state control and accept poorer service.")
                    .does(&[Loyal(3), Mood(Of::Business, -10), Now(Approval, -2)]),
            ]),
    ]),
    chain("prk_zone", "Cooperation with South Korea", Nation("PRK"), &[Over(G::Course, 1), Peace], &[
        step("fence", "A Joint Industrial Park", "factory",
            "South Korea proposes a factory park just north of the border. It would supply the machines, and the North would supply the workers. The army would have to move two armoured divisions.",
            &[
                choose("Build the full park", "Move the troops and gain income, against the wishes of the generals.")
                    .pay(15, 0).does(&[For(Income, 38, 1500), Land("KOR", 8, 3), Heat(At::Korea, -14), Mood(Of::Security, -9), Loyal(-3)]).mark("prk_zone").then("pie", 600, 1000),
                choose("Build a small park", "Employ five hundred workers under strict control.")
                    .does(&[For(Income, 15, 1500), Land("KOR", 4, 1), Heat(At::Korea, -5)]).mark("prk_zone").then("pie", 600, 1000),
                choose("Refuse the offer", "Keep the troops in place and lose the income.")
                    .does(&[Mood(Of::Security, 6), Loyal(4), Heat(At::Korea, 4)]).then("aunt", 700, 1100),
            ]),
        step("pie", "Cakes as Currency", "heart",
            "South Korean managers give workers chocolate cakes, which are then sold on the markets. The cakes have become a sign of the South's wealth. Party officials ask whether to ban them.",
            &[
                choose("Allow the cakes", "Please the workers, although party officials object.")
                    .does(&[Now(Approval, 4), Loyal(-4), Land("KOR", 4, 1), People(Folk::Workers, 7)]).then("aunt", 600, 1000),
                choose("Offer a domestic product", "Replace the cakes with sausages made in the North.")
                    .pay(0, 3).does(&[Loyal(2), Now(Approval, 1)]).then("aunt", 600, 1000),
                choose("Close the park for a month", "Demand more money and risk losing the customers.")
                    .odds(35, Abroad, &[], &[Now(Cash, 25), Loyal(5)], &[For(Income, -28, 800), Land("KOR", -8, -2), Heat(At::Korea, 8), Trust("CHN", -5)]).then("aunt", 600, 1000),
            ]),
        step("aunt", "Family Reunions", "envelope",
            "Families divided since the Korean War are to meet for two hours in a hotel. A man of ninety-one will see his sister for the first time since childhood. Many families ask for further contact.",
            &[
                choose("Allow letters afterwards", "Let families write to each other every month.")
                    .pay(15, 0).odds(60, Home, &[(Did("prk_zone"), 12, "contact in the park caused no unrest")], &[Land("KOR", 10, 3), Legit(8), Heat(At::Korea, -10), Now(Prestige, 6)], &[Loyal(-7)]),
                choose("Hold the meeting as agreed", "Allow two hours without further contact.")
                    .does(&[Land("KOR", 4, 1), Now(Prestige, 2), Heat(At::Korea, -3)]),
                choose("Postpone the meeting", "Wait until military exercises are over, although many relatives are old.")
                    .does(&[Land("KOR", -6, 0), Loyal(3), Legit(-3), Heat(At::Korea, 3)]),
            ]),
    ]),
    chain("prk_radio", "Information in North Korea", Nation("PRK"), &[Over(G::Course, 7)], &[
        step("solder", "Foreign Radio and Television", "music",
            "North Korean radios are fixed to state stations, but people pay to have them altered. The security service estimates that one household in five follows South Korean programmes. It asks for stricter measures.",
            &[
                choose("Improve state programmes", "Compete for the audience with better entertainment.")
                    .pay(10, 5).odds(50, Desk, &[], &[Now(Approval, 5), Legit(5), Loyal(2)], &[Loyal(-3)]).then("phone", 700, 1100),
                choose("Offer an amnesty", "Spare people who hand in altered radios.")
                    .does(&[Unrest(-3), Mood(Of::Security, -3), Legit(2)]).mark("prk_mild").then("phone", 700, 1100),
                choose("Search homes", "Punish listeners and spread fear.")
                    .does(&[Loyal(5), Legit(-7), People(Folk::Clerks, -8), Unrest(4)]).then("phone", 700, 1100),
            ]),
        step("phone", "A Mobile Telephone Network", "cpu",
            "A foreign company offers to build a mobile network for calls within the country. It would help families and traders. The security service fears that information will spread more freely.",
            &[
                choose("Build a public network", "Allow ordinary people to use mobile telephones.")
                    .pay(5, 8).does(&[For(Income, 24, 1800), People(Folk::Clerks, 9), Loyal(-6), Science(30)]).mark("prk_phones").then("youth", 800, 1200),
                choose("Restrict it to officials", "Improve administration without giving the public access.")
                    .pay(0, 3).does(&[Loyal(5), Now(Administration, 2)]).then("youth", 800, 1200),
                choose("Require court approval for taps", "Protect private calls by law.")
                    .only(VOTE).pay(10, 5).does(&[Mood(Of::Civic, 9), Legit(5), For(Income, 14, 1600)]).then("youth", 800, 1200),
                choose("Build it with full surveillance", "Allow telephones and let the security service listen.")
                    .only(CLOSED).pay(0, 8).does(&[For(Income, 18, 1600), For(Covert, 10, 1500), Legit(-4), Loyal(3)]).then("youth", 800, 1200),
                choose("Decline the offer", "Prevent the risk and disappoint the public.")
                    .does(&[Loyal(2), People(Folk::Clerks, -4)]).then("youth", 800, 1200),
            ]),
        step("youth", "The Generation after the Famine", "graduation",
            "Young North Koreans have grown up with markets instead of state rations. They follow the rules in public but feel little loyalty to the party. The leadership is discussing how to win their support.",
            &[
                choose("Offer education and leisure", "Build schools and sports facilities and reward ability.")
                    .pay(5, 25).odds(60, Desk, &[(Did("prk_phones"), 10, "telephones reveal what they want")], &[People(Folk::Students, 11), Science(60), Legit(6)], &[People(Folk::Students, 2)]),
                choose("Send a thousand abroad to study", "Gain knowledge from friendly countries, with a political risk.")
                    .pay(10, 5).does(&[Science(70), With("CHN", 5), Loyal(-5), Heir(5)]),
                choose("Extend military service", "Keep young people under control for three more years.")
                    .does(&[Now(Army, 3), Loyal(3), People(Folk::Students, -9)]),
            ]).echo(&[(Did("prk_mild"), "Many young people still remember the amnesty for altered radios.")]),
    ]),
];
