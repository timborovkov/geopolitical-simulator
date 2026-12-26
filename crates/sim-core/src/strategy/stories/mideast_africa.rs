//! Saudi Arabia, Iran and South Africa.
//!
//! Background around 1 January 2000: Saudi Arabia lived from oil, grew wheat on fossil
//! water, had a population of which about half was under twenty, hosted the pilgrimage
//! and did not let women drive. Iran had elected reformers beside clerical institutions,
//! sold petrol far below cost, was losing water and graduates, and left much of its
//! economy to large foundations. South Africa was six years past apartheid, with one of
//! the world's worst HIV epidemics, power and wealth still divided by its past, ageing
//! gold mines and a power company that asked for new stations. The rest is fiction.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    // ---- Saudi Arabia ------------------------------------------------------------
    chain("sau_barrel", "Saudi Oil Revenue", Nation("SAU"), &[], &[
        step("price", "A Budget Based on Oil", "drop",
            "The kingdom's budget depends almost entirely on the world price of oil. High prices pay for hospitals and wages, and low prices force cuts. The finance minister asks how to prepare for the coming years.",
            &[
                choose("Cut production to raise prices", "Agree lower output with other producers, some of whom may not comply.")
                    .pay(20, 0).odds(55, Abroad, &[(Likes("IRN", 0), 8, "good relations with Tehran")], &[For(Income, 30, 900), With("USA", -5), Now(Prestige, 3)], &[For(Income, -12, 600), Now(Prestige, -3)]).then("palace", 600, 1000),
                choose("Produce more to gain market share", "Accept lower prices and push out producers with higher costs.")
                    .does(&[Plant(Good::Oil, 2), With("USA", 6), With("IRN", -6), With("RUS", -5), For(Income, -8, 600)]).mark("sau_volume").then("palace", 600, 1000),
                choose("Plan for low prices", "Budget cautiously, although members of the royal family object.")
                    .does(&[Loyal(-5), For(Income, 8, 1200), Now(Administration, 1)]).mark("sau_prudent").then("palace", 600, 1000),
            ]),
        step("palace", "Allowances for the Royal Family", "crown",
            "About seven thousand members of the royal family receive an allowance from the state. An auditor has calculated the total cost and reported it only to you. Reform would save money and cause conflict within the family.",
            &[
                choose("Cut allowances by half", "Save money and gain public respect, at the expense of family loyalty.")
                    .pay(15, 0).does(&[For(Income, 14, 2000), Loyal(-10), Legit(7)]).then("fund", 800, 1200),
                choose("Require work in return", "Give family members posts in ministries and hospitals.")
                    .odds(48, Circle, &[(Did("sau_prudent"), 10, "you have already enforced savings")], &[Now(Administration, 3), Legit(4)], &[Loyal(-7)]).then("fund", 800, 1200),
                choose("Let parliament decide", "Submit the allowances to a public vote.")
                    .only(VOTE).pay(5, 0).does(&[For(Income, 10, 1800), Votes(7), Now(EliteSupport, -7)]).then("fund", 700, 1100),
                choose("Set rules in a family council", "Agree limits in private with the senior princes.")
                    .only(CLOSED).pay(20, 0).odds(56, Circle, &[], &[Loyal(4), For(Income, 9, 1800), Heir(8)], &[Loyal(-6)]).then("fund", 700, 1100),
                choose("Keep the allowances", "Avoid a dispute and reward the auditor for his silence.")
                    .does(&[Loyal(5), Legit(-3)]).then("fund", 700, 1100),
            ]),
        step("fund", "Investing the Surplus", "vault",
            "The state has a surplus, which is held in American bonds with a low return. A nephew proposes a fund that would buy harbours, hotels and an airline. Critics consider his plans too risky.",
            &[
                choose("Create an independent fund", "Spread the money widely under the supervision of experts.")
                    .pay(10, 15).does(&[For(Income, 22, 2200), Legit(3)]),
                choose("Let the nephew invest it", "Accept a high risk in the hope of high returns.")
                    .pay(5, 15).odds(40, Luck, &[], &[For(Income, 40, 1800), Now(Prestige, 6)], &[Now(Cash, -25), Now(Prestige, -4), Loyal(-3)]),
                choose("Keep the American bonds", "Accept a low return and maintain good relations with Washington.")
                    .does(&[With("USA", 5), For(Income, 8, 1800)]),
            ]).echo(&[(Did("sau_volume"), "Rival producers remember your earlier increase in production and regard the kingdom as unpredictable.")]),
    ]).driven(&[(Cheap(Good::Oil, 92), 12)]),
    chain("sau_young", "Youth and Work in Saudi Arabia", Nation("SAU"), &[Over(G::Course, 1)], &[
        step("sofa", "Unemployed Graduates", "users",
            "About six million foreigners do most of the practical work in the kingdom. Many Saudi graduates are waiting for a post in the civil service, which has no vacancies. Families demand jobs for their children.",
            &[
                choose("Set job quotas for Saudis", "Require firms to give one job in four to citizens.")
                    .does(&[People(Folk::Students, 6), Mood(Of::Business, -7), For(Income, -6, 1200), Now(Administration, 1)]).mark("sau_quota").then("wheel", 700, 1100),
                choose("Build technical colleges", "Train young people for skilled trades and industry.")
                    .pay(5, 18).odds(55, Desk, &[], &[Science(60), People(Folk::Students, 8), Plant(Good::Chemicals, 1)], &[Now(Cash, -4)]).then("wheel", 700, 1100),
                choose("Expand the civil service", "Create more state posts at a high cost.")
                    .pay(0, 16).does(&[People(Folk::StateEmployees, 7), Loyal(4), Now(Administration, -2)]).then("wheel", 700, 1100),
            ]),
        step("wheel", "Women and Driving", "path",
            "Women are not allowed to drive in the kingdom. A professor of medicine has sent you a calculation of what employing drivers costs the economy. She asks for permission to drive herself to work.",
            &[
                choose("Allow women to drive", "Change the rule by decree, against strong religious opposition.")
                    .pay(25, 0).does(&[Mood(Of::Civic, 12), Mood(Of::Professionals, 9), Mood(Of::Faith, -11), With("all", 2), For(Income, 10, 1800)]).mark("sau_wheel").then("night", 700, 1100),
                choose("Consult the religious scholars", "Seek a ruling that allows gradual change.")
                    .pay(10, 0).odds(45, Home, &[(Happy(Of::Faith, 65), 10, "the scholars trust the palace")], &[Mood(Of::Civic, 8), Mood(Of::Professionals, 6), Legit(4)], &[Mood(Of::Faith, -3), Mood(Of::Civic, -4)]).then("night", 700, 1100),
                choose("Keep the ban", "Satisfy the scholars and disappoint professionals and reformers.")
                    .does(&[Mood(Of::Faith, 6), Mood(Of::Civic, -8), Mood(Of::Professionals, -5)]).then("night", 700, 1100),
            ]),
        step("night", "Leisure for Young People", "music",
            "The kingdom has no cinemas and few public concerts. Many young men race cars through the streets at night. Hospital doctors report serious accidents and ask for safer places to spend free time.",
            &[
                choose("Open cinemas and concert halls", "Expand entertainment, although religious leaders object.")
                    .pay(10, 8).does(&[People(Folk::Students, 11), Mood(Of::Faith, -7), Now(Approval, 3), Plant(Good::Services, 1)]),
                choose("Build a racetrack", "Offer a safe alternative with medical staff on site.")
                    .pay(0, 4).does(&[People(Folk::Students, 5), Now(Approval, 1)]),
                choose("Increase police patrols", "Punish street racing without offering an alternative.")
                    .does(&[Mood(Of::Security, 5), People(Folk::Students, -5)]),
            ]).echo(&[(Did("sau_wheel"), "The professor who asked for permission now drives to work herself.")]),
    ]),
    chain("sau_water", "Water in the Desert", Nation("SAU"), &[], &[
        step("circle", "Wheat from Ancient Water", "grains",
            "Saudi farms grow wheat with groundwater that will not be replaced. The state pays five times the world price for the crop. A hydrologist warns that the reserves will run out.",
            &[
                choose("End the wheat subsidy", "Import grain and save water, against protest from landowners.")
                    .pay(20, 0).does(&[Now(Cash, 20), Now(FoodCapacity, -4), Loyal(-6), Legit(4), For(Income, 8, 2000)]).mark("sau_saved").then("coast", 700, 1100),
                choose("Halve the subsidy", "Reduce costs gradually and limit the resistance.")
                    .does(&[Now(Cash, 8), Loyal(-3)]).then("coast", 700, 1100),
                choose("Hold hearings in farming towns", "Let farmers and experts discuss the reform in public.")
                    .only(VOTE).pay(5, 0).does(&[Votes(4), Mood(Of::Farmers, 3), Now(FoodCapacity, -1), Legit(2)]).then("coast", 700, 1100),
                choose("Compensate the large landowners", "End the subsidy through private payments.")
                    .only(CLOSED).pay(5, 14).does(&[Loyal(4), For(Income, 7, 2000), Legit(-2)]).then("coast", 700, 1100),
                choose("Defend national food production", "Pay for more wheat and accept the loss of water reserves.")
                    .pay(0, 10).does(&[Now(FoodCapacity, 6), Loyal(4), Mood(Of::Farmers, 7)]).mark("sau_wheat").then("coast", 700, 1100),
            ]),
        step("coast", "Drinking Water from the Sea", "waves",
            "Most cities depend on seawater treated in desalination plants. These use a great deal of oil and lie exposed on the coast. The security council warns that Riyadh would run out of water within a week if they failed.",
            &[
                choose("Build underground reservoirs", "Store enough water to supply the city for a month.")
                    .pay(0, 22).does(&[Legit(4), Now(Readiness, 4), Now(EnergyCapacity, 2)]).then("sun", 800, 1200),
                choose("Use solar power for the plants", "Invest in a new technology that saves oil.")
                    .pay(5, 26).odds(58, Desk, &[(Over(G::Science, 15), 8, "your engineers know the technology")], &[Now(EnergyCapacity, 11), Science(60), Now(Prestige, 4)], &[Now(EnergyCapacity, 3)]).then("sun", 800, 1200),
                choose("Protect the plants with air defences", "Buy missiles from abroad, which raises tension in the Gulf.")
                    .pay(0, 18).does(&[Now(Air, 4), With("USA", 5), With("IRN", -4), Heat(At::Gulf, 4)]).then("sun", 800, 1200),
                choose("Keep water cheap", "Avoid any change and continue to pay the high cost.")
                    .does(&[Now(Approval, 1), For(Income, -8, 1200)]).then("sun", 700, 1100),
            ]),
        step("sun", "Farmland Abroad", "tractor",
            "An investment company proposes to lease half a million hectares in Ethiopia or Sudan to grow food for the kingdom. People already live on the land. They have not been consulted.",
            &[
                choose("Lease land and share the harvest", "Leave half the grain and all residents in place.")
                    .pay(10, 12).does(&[Now(FoodCapacity, 7), Land("ETH", 8, 4), Land("SDN", 6, 3), Now(Prestige, 3)]),
                choose("Lease the full area", "Secure more grain and risk a conflict with the host country.")
                    .pay(5, 15).odds(50, Abroad, &[], &[Now(FoodCapacity, 11)], &[Now(FoodCapacity, 2), Land("ETH", -8, -6), Now(Prestige, -5)]),
                choose("Buy grain for a reserve", "Store a year's supply from the world market.")
                    .pay(0, 10).does(&[Now(FoodCapacity, 4), With("BRA", 3)]),
                choose("Take no action", "Leave the supply problem to a later government.")
                    .does(&[Legit(-2)]),
            ]).echo(&[
                (Did("sau_saved"), "The former wheat fields have returned to desert, and the water table has stopped falling."),
                (Did("sau_wheat"), "The first wells in the north have run dry because of wheat farming."),
            ]),
    ]),
    chain("sau_guests", "The Pilgrimage to Mecca", Nation("SAU"), &[Over(G::Course, 1)], &[
        step("tents", "Safety on the Pilgrims' Bridge", "house",
            "About two million pilgrims gather in Mecca every year. An engineer warns that the bridge used by the crowds is dangerously narrow. He asks for a decision before the next pilgrimage.",
            &[
                choose("Build a wider bridge", "Protect pilgrims with a new and expensive structure.")
                    .pay(5, 28).does(&[Legit(8), Mood(Of::Faith, 8), Region("southeast_asia", 2), Region("south_asia", 2)]).mark("sau_bridge").then("quota", 500, 900),
                choose("Train a thousand stewards", "Direct the crowds better at a lower cost.")
                    .pay(0, 4).odds(66, Desk, &[], &[Legit(3), Mood(Of::Faith, 3)], &[Legit(-9), Now(Prestige, -7), Mood(Of::Faith, -7)]).then("quota", 500, 900),
                choose("Keep the present arrangement", "Save money and accept the risk of a fatal crush.")
                    .odds(55, Luck, &[], &[], &[Legit(-12), Now(Prestige, -9), Mood(Of::Faith, -9), With("all", -2)]).then("quota", 500, 900),
            ]),
        step("quota", "Pilgrimage Quotas", "globe",
            "Each country receives a thousand places for every million Muslims. Indonesia asks for a larger share, and Iran demands better treatment of its pilgrims. Many visitors complain about high prices.",
            &[
                choose("Expand the pilgrimage sites", "Build transport and accommodation for more visitors.")
                    .pay(5, 20).odds(65, Desk, &[(Did("sau_bridge"), 12, "the new bridge has proved safe")], &[For(Income, 16, 2000), Region("southeast_asia", 4), Region("south_asia", 4), Region("africa", 2)], &[Now(Approval, -2), For(Income, 5, 1200)]).then("old", 700, 1100),
                choose("Invite the Iranian delegation", "Use the pilgrimage to improve relations with Tehran.")
                    .pay(15, 0).odds(55, Abroad, &[(Dislikes("IRN", 40), -12, "relations with Tehran are hostile")], &[With("IRN", 14), Heat(At::Gulf, -10), Now(Tension, -2)], &[With("IRN", -4)]).then("old", 700, 1100),
                choose("Keep the present quotas", "Apply the same clear rule to every country.")
                    .does(&[Now(Administration, 1)]).then("old", 700, 1100),
            ]),
        step("old", "The Old Quarter of Mecca", "buildings",
            "A developer wants to replace historic houses near the Grand Mosque with hotel towers. A historian asks for the last eleven houses with carved balconies to be protected. The city needs more rooms for pilgrims.",
            &[
                choose("Protect the historic houses", "Move the hotel project elsewhere, to the developer's disappointment.")
                    .does(&[Mood(Of::Faith, 5), Now(Prestige, 4), Mood(Of::Business, -5)]),
                choose("Build the hotel towers", "Gain ten thousand beds and lose part of the city's heritage.")
                    .does(&[For(Income, 18, 2000), Mood(Of::Business, 7), Mood(Of::Faith, -5), Now(Prestige, -2)]),
                choose("Move the balconies to a museum", "Allow construction and preserve some of the old work.")
                    .pay(0, 3).does(&[Now(Prestige, 1), For(Income, 10, 1500)]),
            ]),
    ]),
    chain("sau_after", "Preparing for the End of Oil", Nation("SAU"), &[Over(G::Course, 10)], &[
        step("chart", "Declining Demand for Oil", "lightning",
            "The kingdom's oil reserves will last for about seventy years, but demand may fall much sooner. The planning ministry points to the spread of electric cars. It asks for a strategy for the economy.",
            &[
                choose("Develop new industries", "Invest in metals, chemicals and medicines.")
                    .pay(10, 30).odds(52, Desk, &[(Did("sau_quota"), 6, "more Saudis work in industry")], &[Plant(Good::Metals, 2), Plant(Good::Chemicals, 2), Plant(Good::Pharma, 1), For(Income, 14, 2200)], &[Now(Cash, -10), Plant(Good::Chemicals, 1)]).mark("sau_makes").then("tax", 900, 1300),
                choose("Sell shares in the oil company", "Raise money from investors, who will demand open accounts.")
                    .pay(15, 0).does(&[Now(Cash, 90), Loyal(-6), Now(Administration, 2), With("USA", 4)]).then("tax", 900, 1300),
                choose("Sell oil faster", "Increase output while demand lasts, at the expense of other producers.")
                    .does(&[Plant(Good::Oil, 2), Now(Cash, 20), With("RUS", -5), With("IRN", -5), Mood(Of::Civic, -3)]).then("tax", 900, 1300),
            ]),
        step("tax", "The First Tax", "scroll",
            "The government plans the first general tax, at five per cent on goods. Until now citizens have paid little and had little say in politics. A teacher in Jeddah has publicly asked what they will receive in return.",
            &[
                choose("Create an elected council", "Give citizens a view of the budget in return for the tax.")
                    .pay(30, 0).does(&[Legit(13), Mood(Of::Civic, 12), Loyal(-10), For(Income, 14, 2000)]),
                choose("Pay benefits to poor families", "Introduce the tax and compensate those on low incomes.")
                    .pay(5, 8).odds(62, Desk, &[(Did("sau_makes"), 8, "new industries pay wages")], &[For(Income, 20, 2000), Now(Administration, 2)], &[Now(Approval, -4), Unrest(5)]),
                choose("Postpone the tax", "Keep the public satisfied and accept a larger deficit.")
                    .does(&[Loyal(4), Now(Approval, 2), For(Income, -12, 1500)]),
            ]),
    ]),
    // ---- Iran --------------------------------------------------------------------
    chain("irn_kiosk", "Press and Protest in Iran", Nation("IRN"), &[], &[
        step("queue", "The Reformist Newspapers", "newspaper",
            "Dozens of new newspapers report on corruption, the courts and culture. They are popular with students and reformers. Conservative judges want to close many of them.",
            &[
                choose("Protect the newspapers", "Defend press freedom against the judiciary and conservative clergy.")
                    .pay(20, 0).does(&[Mood(Of::Civic, 12), People(Folk::Students, 8), Mood(Of::Faith, -6), Loyal(-5), With("FRA", 4), With("DEU", 4)]).mark("irn_press").then("dorm", 400, 800),
                choose("Do not intervene", "Leave the dispute to the courts and the editors.")
                    .does(&[Mood(Of::Civic, 1), Legit(1)]).then("dorm", 400, 800),
                choose("Close twelve newspapers", "Silence the strongest critics and anger students and reformers.")
                    .does(&[Loyal(6), Mood(Of::Faith, 4), Mood(Of::Civic, -12), People(Folk::Students, -9), Legit(-4)]).mark("irn_closed").then("dorm", 400, 800),
            ]),
        step("dorm", "A Student Occupation", "graduation",
            "Students have occupied a university canteen. The protest began over poor food and has grown into a list of forty demands, including political freedom. The university asks the government for instructions.",
            &[
                choose("Discuss the demands in person", "Meet the students and answer each point.")
                    .odds(58, Home, &[(Did("irn_press"), 10, "the press reports fairly on you"), (Did("irn_closed"), -10, "students resent the newspaper bans")], &[Legit(7), People(Folk::Students, 9), Unrest(-7)], &[Loyal(-5), Unrest(5)]).then("scarf", 700, 1100),
                choose("Improve the canteen and wait", "Meet the simplest demand and let the protest lose strength.")
                    .pay(0, 1).does(&[Unrest(-3), People(Folk::Students, 2)]).then("scarf", 700, 1100),
                choose("Send the militia", "End the occupation by force and cause lasting anger.")
                    .does(&[Unrest(-3), Loyal(5), Mood(Of::Security, 5), People(Folk::Students, -13), Legit(-8), Infamy(5)]).then("scarf", 700, 1100),
            ]),
        step("scarf", "The Dress Code", "people",
            "Many women in Tehran wear their headscarves more loosely than the law allows. A police commander demands stricter enforcement. Professional women ask the state to stop controlling their clothes.",
            &[
                choose("End the street patrols", "Use the police for other work, although the clergy object.")
                    .pay(20, 0).does(&[Mood(Of::Civic, 10), Mood(Of::Professionals, 8), Mood(Of::Faith, -8), Loyal(-6), Now(Approval, 3)]),
                choose("Let each city decide", "Allow local rules that differ across the country.")
                    .does(&[Mood(Of::Civic, 3), Mood(Of::Faith, -2)]),
                choose("Enforce stricter rules", "Please conservatives and provoke protest among women and the young.")
                    .does(&[Mood(Of::Faith, 7), Loyal(5), Mood(Of::Civic, -11), Mood(Of::Professionals, -7), Unrest(5)]),
            ]),
    ]),
    chain("irn_petrol", "Iran's Oil and Gas", Nation("IRN"), &[], &[
        step("tanker", "Cheap Petrol", "drop",
            "Petrol in Iran is cheaper than bottled water. Consumption is high, smugglers sell it abroad, and the country has too few refineries to meet demand. The subsidy is a heavy burden on the budget.",
            &[
                choose("Raise prices and compensate people", "Pay cash to every household before the price rises.")
                    .pay(20, 10).odds(56, Desk, &[(Over(G::Approval, 55), 6, "high public trust")], &[For(Income, 26, 2000), Now(EnergyCapacity, 5), Legit(4)], &[Unrest(10), Now(Approval, -4)]).mark("irn_priced").then("gas", 700, 1100),
                choose("Build refineries", "Produce more petrol at home, using parts bought despite sanctions.")
                    .pay(5, 26).does(&[Plant(Good::Oil, 1), Plant(Good::Chemicals, 2), Now(EnergyCapacity, 5)]).mark("irn_refined").then("gas", 700, 1100),
                choose("Ration petrol", "Limit purchases with a card and accept a black market.")
                    .does(&[Now(EnergyCapacity, 3), Now(Approval, -3), Unrest(4), For(Income, 8, 1200)]).then("gas", 700, 1100),
                choose("Keep the subsidy", "Avoid protests while losses and smuggling continue.")
                    .does(&[For(Income, -12, 1200), Now(Approval, 1)]).then("gas", 700, 1100),
            ]),
        step("gas", "The Shared Gas Field", "fire",
            "Iran and Qatar share the largest gas field in the world, under the Persian Gulf. Qatar works with foreign companies and extracts gas much faster. Iran must decide how to develop its own side.",
            &[
                choose("Offer foreign firms good terms", "Gain capital and technology, against nationalist opposition.")
                    .pay(20, 0).odds(55, Abroad, &[(Sanctioned, -20, "sanctions deter foreign banks"), (Likes("FRA", 10), 10, "interest from French companies")], &[Plant(Good::Gas, 3), For(Income, 22, 1800), With("FRA", 5), With("JPN", 4)], &[Loyal(-4), Mood(Of::Business, -4)]).then("bill", 800, 1200),
                choose("Develop it alone", "Progress more slowly and avoid dependence on foreign firms.")
                    .pay(5, 24).does(&[Plant(Good::Gas, 1), Science(50), Loyal(5), Now(Prestige, 3)]).mark("irn_selfmade").then("bill", 800, 1200),
                choose("Publish the contracts", "Let voters judge the terms before they are signed.")
                    .only(VOTE).pay(10, 0).does(&[Legit(5), Votes(4), Plant(Good::Gas, 1)]).then("bill", 800, 1200),
                choose("Give it to the Guards' engineers", "Reward the Revolutionary Guards, who lack experience with gas.")
                    .only(CLOSED).does(&[Loyal(6), Mood(Of::Security, 6), Plant(Good::Gas, 1), Mood(Of::Business, -7)]).then("bill", 800, 1200),
                choose("Agree limits with Qatar", "Seek a joint rate of production that protects the field.")
                    .odds(42, Abroad, &[], &[Land("QAT", 10, 3), Heat(At::Gulf, -8), For(Income, 8, 1600)], &[Land("QAT", -2, 0)]).then("bill", 800, 1200),
            ]),
        step("bill", "Sharing the Oil Revenue", "scales",
            "A member of the government has said that every family owns a share of the country's oil. Many now expect payments. The central bank warns that large cash payments would raise prices.",
            &[
                choose("Save it in a public fund", "Let parliament and the central bank control withdrawals together.")
                    .pay(15, 0).does(&[For(Income, 14, 2200), Legit(3), Now(Approval, -2)]),
                choose("Pay cash to every family", "Help the poor quickly and accept rising prices.")
                    .pay(0, 28).does(&[Now(Approval, 5), People(Folk::Precarious, 9), For(PublicMood, -2, 900)]),
                choose("Invest in public works", "Build roads and wells, with a risk of corruption.")
                    .odds(50, Desk, &[(Did("irn_priced"), 8, "earlier payments were made fairly"), (Did("irn_selfmade"), 6, "experienced domestic engineers")], &[People(Folk::Farmers, 7), For(Income, 12, 1600)], &[Legit(-5), Mood(Of::Business, 3)]),
            ]).echo(&[(Did("irn_refined"), "The country now covers more of its petrol demand from its own refineries.")]),
    ]),
    chain("irn_lake", "Water Shortage in Iran", Nation("IRN"), &[Over(G::Course, 2)], &[
        step("ship", "The Shrinking Salt Lake", "waves",
            "A large salt lake in the north-west is drying up. Dams and wells have diverted its water to orchards and sugar beet fields. Salt dust now harms the health of people in nearby villages.",
            &[
                choose("Release water from the dams", "Restore the lake at the expense of fruit growers.")
                    .pay(15, 6).does(&[Mood(Of::Civic, 8), Mood(Of::Farmers, -8), People(Folk::Minorities, 5), Legit(4)]).mark("irn_opened").then("river", 700, 1100),
                choose("Introduce modern irrigation", "Help farmers to use half as much water.")
                    .pay(5, 12).odds(58, Desk, &[], &[Now(FoodCapacity, 6), Mood(Of::Farmers, 6), Mood(Of::Civic, 5)], &[Now(FoodCapacity, 1)]).mark("irn_drip").then("river", 700, 1100),
                choose("Let the lake towns vote", "Leave the distribution of water to the people affected.")
                    .only(VOTE).does(&[Legit(4), Votes(4), Mood(Of::Civic, 4), Now(FoodCapacity, -2)]).then("river", 700, 1100),
                choose("Ask preachers to support the lake", "Use Friday sermons to persuade farmers to save water.")
                    .only(CLOSED).does(&[Mood(Of::Faith, 4), Mood(Of::Civic, 4), Legit(2), Mood(Of::Farmers, -5)]).then("river", 700, 1100),
                choose("Build another dam", "Support agriculture for now and make the shortage worse.")
                    .pay(0, 14).does(&[Now(FoodCapacity, 4), Mood(Of::Farmers, 5), Mood(Of::Civic, -8), Unrest(3)]).then("river", 700, 1100),
            ]),
        step("river", "The Dry River in Isfahan", "path",
            "The river through Isfahan has run dry because its water goes to a steelworks and a neighbouring province. Both the city and the farmers demand a greater share. The two provinces blame each other.",
            &[
                choose("Let the river flow for a month", "Please the city and reduce steel production.")
                    .does(&[Now(Approval, 4), Legit(3), Plant(Good::Steel, -1), Mood(Of::Business, -4)]).then("ground", 800, 1200),
                choose("Move the steelworks to the coast", "Accept a high cost to end the use of river water.")
                    .pay(10, 25).does(&[Plant(Good::Steel, 1), Mood(Of::Civic, 7), Legit(4)]).then("ground", 800, 1200),
                choose("Form a joint committee", "Ask both provinces to negotiate a fair division.")
                    .odds(40, Desk, &[(Did("irn_drip"), 12, "farmers now need less water")], &[Unrest(-5), Now(Administration, 1)], &[Unrest(6), Mood(Of::Farmers, -5)]).then("ground", 800, 1200),
            ]),
        step("ground", "Tehran Is Sinking", "buildings",
            "The ground under Tehran is sinking because too much water is pumped from below the city. Railway lines and buildings are already damaged. A geologist asks for strict limits on wells.",
            &[
                choose("Close illegal wells", "Begin with those of powerful foundations and the armed forces.")
                    .pay(25, 0).odds(48, Circle, &[(Did("irn_opened"), 10, "you have enforced water limits before")], &[Legit(9), Mood(Of::Civic, 8), Now(FoodCapacity, 3)], &[Loyal(-9)]),
                choose("Pipe water from the sea", "Build an expensive pipeline that uses a great deal of energy.")
                    .pay(0, 38).does(&[Now(FoodCapacity, 5), Now(EnergyCapacity, -3), Plant(Good::Machinery, 1)]),
                choose("Fund further research", "Support the geologist without limiting the use of water.")
                    .does(&[Mood(Of::Professionals, 3), Legit(-2)]),
            ]),
    ]),
    chain("irn_foundations", "Power and Business in Iran", Nation("IRN"), &[Over(G::Course, 3)], &[
        step("books", "The Religious Foundations", "vault",
            "After the revolution, confiscated property was given to charitable foundations. They now control about a fifth of the economy, pay no tax and publish no accounts. Tax inspectors were refused access.",
            &[
                choose("Tax the foundations", "Treat them like other companies, against powerful resistance.")
                    .pay(30, 0).odds(44, Circle, &[(Happy(Of::Faith, 60), 10, "support from the clergy")], &[For(Income, 34, 2200), Legit(8), Mood(Of::Business, 8)], &[Loyal(-11), Now(EliteSupport, -6), Legit(1)]).mark("irn_taxed").then("tower", 700, 1100),
                choose("Ask them to build hospitals", "Request help for the poor without changing their privileges.")
                    .pay(10, 0).does(&[People(Folk::Precarious, 7), Now(Approval, 2), Loyal(1)]).then("tower", 700, 1100),
                choose("Leave them alone", "Keep their political support at the expense of other businesses.")
                    .does(&[Loyal(6), Mood(Of::Business, -5), For(Income, -6, 1200)]).then("tower", 700, 1100),
            ]),
        step("tower", "The Guards as Contractors", "shield",
            "A construction company of the Revolutionary Guards has won the contracts for a metro line and a dam. Other firms withdrew their bids under pressure. The work is good, but nobody may examine the costs.",
            &[
                choose("Require open competition", "Award contracts by fair rules and challenge the Guards.")
                    .pay(20, 0).odds(46, Desk, &[(Did("irn_taxed"), 12, "the foundations now pay tax")], &[Now(Administration, 4), Legit(6), Mood(Of::Business, 9), For(Income, 12, 1800)], &[Loyal(-8), Mood(Of::Security, -6)]),
                choose("Let the Guards continue", "Finish the projects and strengthen their economic power.")
                    .does(&[Mood(Of::Security, 9), Loyal(6), Now(EnergyCapacity, 3), Mood(Of::Business, -8), Now(Administration, -1)]),
                choose("Divide the work", "Let the Guards build and civilian companies operate the lines.")
                    .pay(10, 4).does(&[Mood(Of::Security, 3), Now(Approval, 2), For(Income, 6, 1500)]),
            ]),
    ]),
    chain("irn_lounge", "Talent and Isolation in Iran", Nation("IRN"), &[Over(G::Course, 8)], &[
        step("medal", "Graduates Leave the Country", "medal",
            "Many of Iran's best science students leave after they win international prizes. They seek better research and more freedom abroad. Universities ask what can persuade them to stay.",
            &[
                choose("Found an independent institute", "Offer open research without interference from the security services.")
                    .pay(15, 16).does(&[Science(130), Mood(Of::Professionals, 9), People(Folk::Students, 7), Loyal(-4)]).mark("irn_institute").then("bridge", 800, 1200),
                choose("Invite scientists back to teach", "Fund visits of one month a year for Iranians abroad.")
                    .pay(15, 3).odds(60, Home, &[(Did("irn_press"), 10, "the press has more freedom")], &[Science(70), With("USA", 4), With("FRA", 4), Mood(Of::Professionals, 6)], &[Mood(Of::Professionals, -5), Loyal(-3)]).then("bridge", 800, 1200),
                choose("Restrict their departure", "Keep graduates at home by force and lose their trust.")
                    .does(&[Mood(Of::Professionals, -11), People(Folk::Students, -9), Loyal(3), Legit(-4)]).then("bridge", 800, 1200),
            ]),
        step("bridge", "A Message from Washington", "envelope",
            "A neutral embassy has delivered an unofficial message from an American official. He asks whether the two governments could talk about earthquakes, drugs or trade. Contact would be controversial at home.",
            &[
                choose("Propose talks on nine subjects", "Seek a broad improvement in relations at a political risk.")
                    .pay(30, 0).odds(42, Abroad, &[(Dislikes("USA", 60), -12, "relations with Washington are hostile"), (Did("irn_institute"), 8, "scientists are already in contact")], &[With("USA", 28), Relief("USA"), Now(Tension, -5), Heat(At::Gulf, -14), Now(Prestige, 9), Loyal(-5)], &[Loyal(-9), With("USA", -4)]),
                choose("Discuss earthquake relief only", "Begin with a subject that causes little opposition.")
                    .pay(10, 0).does(&[With("USA", 8), With("JPN", 4), Loyal(-2)]),
                choose("Publish the message", "End the contact and win approval from hardliners.")
                    .does(&[Loyal(8), With("USA", -10), Mood(Of::Security, 5), Now(Tension, 2)]),
            ]),
    ]),
    // ---- South Africa ------------------------------------------------------------
    chain("zaf_clinic", "AIDS in South Africa", Nation("ZAF"), &[], &[
        step("nurse", "Treatment for HIV", "medic",
            "About one adult in five carries HIV. Effective medicine exists, but a month's supply costs more than many patients earn in a year. Some members of the government question the scientific evidence, while clinics demand immediate action.",
            &[
                choose("Treat all patients", "Buy or produce medicine at once, despite cost and patent disputes.")
                    .pay(20, 35).does(&[Legit(9), People(Folk::Precarious, 11), For(PublicMood, 3, 2000), With("USA", -3), Now(Prestige, 4)]).mark("zaf_treated").then("patent", 500, 900),
                choose("Treat mothers and children first", "Prevent infection at birth with a cheap and effective drug.")
                    .pay(5, 10).does(&[Legit(4), People(Folk::Precarious, 5)]).then("patent", 500, 900),
                choose("Order a review of the science", "Delay treatment and lose the trust of doctors and patients.")
                    .does(&[Legit(-9), Mood(Of::Professionals, -10), Mood(Of::Civic, -10), For(Income, -10, 1500)]).mark("zaf_doubt").then("patent", 500, 900),
            ]),
        step("patent", "The Patent Case", "gavel",
            "Drug companies are suing the government because it wants to import cheaper copies from India. They defend their patents. Thousands of patients are demonstrating outside the court.",
            &[
                choose("Contest the case", "Defend the law in court and in public.")
                    .pay(20, 0).odds(64, Home, &[(Did("zaf_treated"), 12, "treatment has already begun"), (Did("zaf_doubt"), -20, "your own review is used against you")], &[Legit(7), Now(Prestige, 8), With("IND", 6), With("BRA", 5), Region("africa", 4)], &[Legit(-5), Now(Cash, -8)]).then("orphan", 700, 1100),
                choose("Agree on a discount", "Accept a large price cut and drop the import plan.")
                    .pay(5, 8).does(&[People(Folk::Precarious, 5), Mood(Of::Business, 4), Now(Approval, 1)]).then("orphan", 700, 1100),
                choose("Produce the drugs at home", "Build a factory that creates jobs and supplies clinics.")
                    .pay(5, 22).does(&[Plant(Good::Pharma, 1), Science(40), Mood(Of::Labour, 5)]).then("orphan", 700, 1100),
                choose("Withdraw the law", "Avoid a dispute with the companies at the expense of patients.")
                    .does(&[Legit(-7), Mood(Of::Civic, -10), With("USA", 4)]).then("orphan", 700, 1100),
            ]),
        step("orphan", "Orphans of the Epidemic", "heart",
            "A social worker describes a family of four children in KwaZulu-Natal whose parents have died. The eldest, aged eleven, runs the household. Children in such homes cannot receive grants without an adult's signature.",
            &[
                choose("Reform support for orphans", "Provide grants, pensions for grandparents and school meals.")
                    .pay(5, 18).does(&[People(Folk::Precarious, 9), Legit(6), Votes(8)]),
                choose("Pay neighbours who help", "Support forty thousand women who care for orphans without pay.")
                    .pay(5, 10).does(&[Mood(Of::Civic, 9), People(Folk::Precarious, 6), Mood(Of::Labour, 3)]),
                choose("Accept a child's signature", "Remove one obstacle without increasing support.")
                    .does(&[Legit(2), People(Folk::Precarious, 2)]),
            ]).echo(&[(Did("zaf_treated"), "A nurse near Durban reports that deaths are falling and more healthy children are being born.")]),
    ]),
    chain("zaf_grid", "South Africa's Power Supply", Nation("ZAF"), &[], &[
        step("memo", "A Warning from the Power Company", "lightning",
            "Millions of homes have been connected to the grid since the end of apartheid, but no new power stations have been built. The state company warns that shortages will begin within a few years. The Treasury has not responded.",
            &[
                choose("Order two large coal stations", "Build great capacity, with a risk of delays and high costs.")
                    .pay(5, 35).odds(50, Desk, &[(Over(G::Administration, 75), 10, "experienced engineers")], &[Now(EnergyCapacity, 18), Plant(Good::Coal, 1)], &[Now(EnergyCapacity, 4), Legit(-5), For(Income, -6, 1500)]).mark("zaf_coal").then("shed", 700, 1200),
                choose("Admit private producers", "Attract investment, against opposition from the unions.")
                    .pay(20, 0).does(&[Now(EnergyCapacity, 9), Mood(Of::Business, 8), Mood(Of::Labour, -9)]).mark("zaf_private").then("shed", 700, 1200),
                choose("Postpone the decision", "Spend on other needs while the shortage grows.")
                    .does(&[Now(EnergyCapacity, -8)]).then("shed", 700, 1100),
            ]),
        step("shed", "Scheduled Power Cuts", "clock",
            "The power company now cuts electricity district by district for two hours at a time. Restaurants cook with gas, and mines have had to stop work. Residents demand a solution.",
            &[
                choose("Pay large smelters to pause", "Free electricity for homes at the expense of metal production.")
                    .pay(0, 12).does(&[Now(Approval, 3), Plant(Good::Metals, -1), Now(EnergyCapacity, 4)]).then("sunroof", 700, 1100),
                choose("Reform the power company", "Cut management and corruption, against resistance within the company.")
                    .pay(20, 0).odds(50, Desk, &[(Did("zaf_coal"), -6, "contractors have powerful allies"), (Did("zaf_private"), 8, "private producers now compete")], &[Now(EnergyCapacity, 8), Now(Administration, 3), Legit(5)], &[Mood(Of::Labour, -7), Votes(-5)]).then("sunroof", 700, 1100),
                choose("Accept the power cuts", "Continue the timetable at a cost to the economy.")
                    .does(&[Now(Approval, -4), For(Income, -12, 700)]).then("sunroof", 700, 1100),
            ]),
        step("sunroof", "Solar Power in the Northern Cape", "star",
            "The Northern Cape has more than three hundred sunny days a year. A former miner sells electricity from his own solar panels to neighbours. The state power company wants to know whether this is legal.",
            &[
                choose("Legalise private sales", "End the state monopoly and allow anyone to supply power.")
                    .pay(20, 0).does(&[Now(EnergyCapacity, 10), Mood(Of::Business, 6), People(Folk::Precarious, 4), Mood(Of::Labour, -4)]),
                choose("Build large solar farms", "Seek finance from Germany and France.")
                    .pay(10, 5).odds(60, Abroad, &[(Likes("DEU", 15), 10, "interest from Berlin")], &[Now(EnergyCapacity, 12), With("DEU", 5), With("FRA", 5), Science(30)], &[Now(EnergyCapacity, 3)]),
                choose("Fine the owner", "Protect the state monopoly against small competitors.")
                    .does(&[Now(Approval, -3), Mood(Of::Labour, 2)]),
            ]),
    ]).driven(&[(Under(G::Energy, 115), 8)]),
    chain("zaf_shaft", "Mining in South Africa", Nation("ZAF"), &[Over(G::Course, 1)], &[
        step("gold", "Work in the Deep Gold Mines", "mountains",
            "Gold is now mined at depths of up to four kilometres in extreme heat. Miners live in crowded hostels, and many suffer from lung disease. The companies want lower costs, while the union demands better safety.",
            &[
                choose("Improve safety and wages", "Compensate sick miners, at the expense of the companies.")
                    .pay(15, 5).does(&[Mood(Of::Labour, 11), Mood(Of::Business, -7), Legit(5), Plant(Good::Metals, -1)]).mark("zaf_lungs").then("platinum", 600, 1000),
                choose("Transfer shares to black owners", "Require a quarter of each mine to change hands.")
                    .pay(15, 0).odds(52, Desk, &[], &[People(Folk::Owners, 5), Legit(6), Votes(6)], &[Legit(-5), Mood(Of::Labour, -5), Mood(Of::Business, -4)]).mark("zaf_shares").then("platinum", 600, 1000),
                choose("Hold public hearings", "Let owners, miners and families testify.")
                    .only(VOTE).pay(12, 2).does(&[Legit(7), Votes(6), Mood(Of::Labour, 5), Mood(Of::Business, -3)]).then("platinum", 600, 1000),
                choose("Nationalise the mines", "Please the unions and frighten private investors.")
                    .only(CLOSED).pay(15, 20).does(&[Mood(Of::Labour, 8), Mood(Of::Business, -13), Loyal(4), Plant(Good::Metals, 1)]).then("platinum", 600, 1000),
                choose("Support the companies", "Protect investment at the expense of the workers.")
                    .does(&[Mood(Of::Business, 8), Mood(Of::Labour, -8), For(Income, 8, 1200)]).then("platinum", 600, 1000),
            ]),
        step("platinum", "The Platinum Strike", "fist",
            "Three thousand platinum miners are on strike and have gathered at the entrance to a mine. They no longer trust their union. Armed police stand nearby, and officials fear violence.",
            &[
                choose("Speak to the strikers", "Go to the mine and negotiate in person.")
                    .odds(56, Home, &[(Did("zaf_lungs"), 15, "the safety law is remembered")], &[Legit(10), Unrest(-9), Mood(Of::Labour, 9)], &[Now(Approval, -3), Unrest(3)]).then("museum", 700, 1100),
                choose("Withdraw the police and mediate", "Ask a bishop to lead talks between the two sides.")
                    .pay(10, 3).does(&[Unrest(-4), Mood(Of::Labour, 4), Mood(Of::Business, -4), Legit(2)]).then("museum", 700, 1100),
                choose("Clear the site by force", "End the strike quickly at the risk of many deaths.")
                    .odds(40, Force, &[], &[Unrest(-3), Mood(Of::Business, 5), Mood(Of::Labour, -10)], &[Legit(-15), Unrest(13), Mood(Of::Labour, -16), Now(Prestige, -9), Infamy(5)]).then("museum", 700, 1100),
            ]),
        step("museum", "Processing Platinum at Home", "package",
            "South Africa holds about three quarters of the world's known platinum. It exports the raw metal and imports expensive products made from it. A chemist proposes to build an industry at home.",
            &[
                choose("Build a platinum industry", "Invest in laboratories and factories over many years.")
                    .pay(10, 24).odds(54, Desk, &[(Over(G::Energy, 118), 12, "a reliable electricity supply")], &[Plant(Good::Chemicals, 2), Plant(Good::Vehicles, 1), Science(70), People(Folk::Workers, 7)], &[Now(Cash, -5)]),
                choose("Tax raw exports", "Increase revenue at the expense of buyers in China and Japan.")
                    .does(&[Now(Cash, 18), Mood(Of::Business, -6), With("CHN", -4), With("JPN", -4)]),
                choose("Export the raw metal", "Continue as before and leave processing to others.")
                    .does(&[Plant(Good::Metals, 1), For(Income, 6, 1200)]),
            ]).echo(&[(Did("zaf_shares"), "The new shareholders of the mines oppose any further reform.")]),
    ]),
    chain("zaf_claim", "Land Reform in South Africa", Nation("ZAF"), &[Over(G::Course, 1)], &[
        step("deed", "A Claim to a Family Farm", "tractor",
            "A man claims a farm that was taken from his grandfather in 1937. The present owner was born there and also has valid papers. Thousands of similar claims are waiting for a decision.",
            &[
                choose("Buy and return the land", "Pay the owner a fair price at the expense of the budget.")
                    .pay(10, 20).does(&[Legit(6), People(Folk::Farmers, 7), Mood(Of::Farmers, 2), Votes(5)]).mark("zaf_bought").then("harvest", 600, 1000),
                choose("Allow seizure without payment", "Change the constitution, although banks and farmers warn of losses.")
                    .pay(30, 0).odds(45, Circle, &[], &[People(Folk::Precarious, 10), Votes(14), Mood(Of::Business, -13), Now(FoodCapacity, -5)], &[Votes(-6), Mood(Of::Business, -8), Legit(-3)]).then("harvest", 600, 1000),
                choose("Settle claims in the villages", "Hold open hearings with a judge and local residents.")
                    .only(VOTE).pay(10, 6).does(&[Legit(5), Votes(5), People(Folk::Farmers, 5)]).then("harvest", 600, 1000),
                choose("Assign farms by decree", "Redistribute land quickly, partly to political allies.")
                    .only(CLOSED).does(&[People(Folk::Precarious, 5), Loyal(5), Now(FoodCapacity, -4), Mood(Of::Business, -8)]).then("harvest", 600, 1000),
                choose("Leave it to the claims court", "Follow the usual procedure, which will take many years.")
                    .does(&[Legit(-3), People(Folk::Precarious, -4)]).then("harvest", 600, 1000),
            ]),
        step("harvest", "New Farmers without Support", "grains",
            "Forty families have received the farm but lack machines, credit and training. A drought is now threatening their maize. They ask the government for help.",
            &[
                choose("Provide training and tractors", "Support the new farmers for ten years.")
                    .pay(5, 14).odds(64, Desk, &[(Did("zaf_bought"), 14, "the former owner offers advice")], &[Now(FoodCapacity, 8), Legit(7), People(Folk::Farmers, 8)], &[Now(FoodCapacity, 1)]),
                choose("Create large cooperatives", "Combine the plots under a single manager.")
                    .pay(0, 7).does(&[Now(FoodCapacity, 4), Mood(Of::Farmers, -5), Now(Administration, -1)]),
                choose("Offer no further help", "Save money and accept that many farms will fail.")
                    .does(&[Now(FoodCapacity, -3), People(Folk::Farmers, -6)]),
            ]),
    ]),
    chain("zaf_river", "Migration to South Africa", Nation("ZAF"), &[Over(G::Course, 7)], &[
        step("reeds", "Refugees from Zimbabwe", "people",
            "A crisis in Zimbabwe has driven about a million people across the Limpopo river. Some have skills that the country needs. Many South Africans fear more competition for jobs.",
            &[
                choose("Give migrants legal papers", "Allow them to work, pay tax and report crimes.")
                    .pay(20, 8).does(&[For(Income, 9, 1800), People(Folk::Precarious, -5), Now(Prestige, 4), Region("africa", 4), Votes(-6)]).mark("zaf_papers").then("fire", 500, 900),
                choose("Press Zimbabwe for reform", "Speak openly with its leader about the end of his rule.")
                    .pay(20, 0).odds(40, Abroad, &[(Over(G::Prestige, 55), 10, "high standing in Africa")], &[Land("ZWE", 10, 14), Now(Prestige, 7), Region("africa", 3)], &[Land("ZWE", -4, -4), Now(Prestige, -3)]).then("fire", 500, 900),
                choose("Use quiet diplomacy", "Avoid public criticism, which disappoints civic groups.")
                    .does(&[Land("ZWE", 2, -5), Mood(Of::Civic, -6)]).then("fire", 500, 900),
            ]),
        step("fire", "Attacks on Foreign Shops", "fire",
            "Shops owned by foreigners have been set on fire in eleven townships. In one of them an elderly woman is protecting a Somali grocer. Residents and migrants look to the government.",
            &[
                choose("Go to the township", "Stand with the residents who oppose the violence.")
                    .odds(66, Home, &[(Did("zaf_papers"), 6, "migrants have legal papers")], &[Legit(10), Unrest(-8), Now(Prestige, 6), Region("africa", 4)], &[Unrest(3), Votes(-5)]),
                choose("Send in the army", "Restore order with troops, which recalls the years of apartheid.")
                    .does(&[Unrest(-6), Mood(Of::Security, 5), Mood(Of::Civic, -5), Legit(-2)]),
                choose("Promise fewer foreigners", "Win some votes and encourage further hostility.")
                    .does(&[Votes(8), Region("africa", -7), Now(Prestige, -7), People(Folk::Minorities, -9)]),
            ]),
    ]),
];
