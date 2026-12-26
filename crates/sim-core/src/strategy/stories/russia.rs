//! Russia.
//!
//! Background around 1 January 2000: a default behind it, most of the export income
//! from oil and gas, great companies bought cheaply in the 1990s, a war in the North
//! Caucasus, a population falling by hundreds of thousands a year, gas sold to Europe
//! through Ukraine, and a Black Sea Fleet that rents its main port on Ukrainian soil
//! under a treaty of 1997. Crimea is Ukrainian throughout. The rest is fiction.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("rus_tycoons", "The Oligarchs", Nation("RUS"), &[], &[
        step("dinner", "Terms for the Oligarchs", "briefcase",
            "A small group of businessmen acquired much of Russia's oil and metal industry at very low prices during the privatisations of the nineties. They now want to know whether the government will accept those deals.",
            &[
                choose("Business without politics", "Leave their property alone as long as they stay out of public affairs.")
                    .odds(62, Home, &[(Happy(Of::Security, 55), 6, "the security services back you")], &[Mood(Of::Business, 4), Legit(4), Now(Influence, 15)], &[Mood(Of::Business, -8), Legit(-3)]).mark("rus_deal").then("case", 700, 1100),
                choose("Collect unpaid taxes", "Present them with large tax bills for past years.")
                    .pay(15, 0).does(&[Now(Cash, 40), Mood(Of::Business, -10), Now(Approval, 3)]).mark("rus_paid").then("case", 700, 1100),
                choose("Take back the oil companies", "Use prosecutions and auctions to return the industry to the state, alarming Western investors.")
                    .pay(20, 0).does(&[For(Income, 22, 1800), Mood(Of::Business, -15), Mood(Of::Security, 7), With("USA", -6), With("GBR", -5)]).mark("rus_seized").then("case", 700, 1100),
                choose("Leave the matter open", "The businessmen are relieved, and the public sees favouritism.")
                    .does(&[Mood(Of::Business, 5), Legit(-3), Now(EliteSupport, 3)]).then("case", 600, 1000),
            ]),
        step("case", "A Critical Media Owner", "newspaper",
            "The richest of the oligarchs has bought a newspaper and a television channel that criticise the government. The Security Council has collected evidence against his business and asks for permission to act.",
            &[
                choose("Answer him in the media", "Compete for viewers with better news and arguments.")
                    .pay(20, 3).odds(48, Circle, &[(Lives(Statute::FreePress), 10, "people can compare both channels")], &[Now(Approval, 4), Legit(5)], &[Now(Approval, -4), Votes(-10)]).then("heirs", 800, 1200),
                choose("Open a criminal case", "Use old financial offences to take control of his channel.")
                    .does(&[Mood(Of::Security, 8), Mood(Of::Civic, -10), Mood(Of::Business, -8), With("all", -2), Legit(-3), Now(Influence, 20)]).mark("rus_folder").then("heirs", 800, 1200),
                choose("Leave the channel alone", "Respect the law and accept criticism, although the security services object.")
                    .does(&[Mood(Of::Civic, 6), Mood(Of::Security, -6), Now(Approval, -1)]).then("heirs", 800, 1200),
            ]),
        step("heirs", "A New Elite", "crown",
            "New owners close to the government now control much of the economy. An official at the Audit Chamber has shown that state companies pay them far more than market prices for steel pipes. He asks what should happen to his report.",
            &[
                choose("Publish the report", "Expose the contracts and protect the official who found them.")
                    .pay(25, 0).does(&[Legit(8), Now(Administration, 3), Now(EliteSupport, -10), Mood(Of::Civic, 8), Loyal(-8)]),
                choose("Ask allies to repay the money", "Settle the matter in private and recover part of the losses.")
                    .odds(60, Circle, &[(Did("rus_folder"), 8, "the earlier prosecution is a warning")], &[Now(Cash, 25), Now(EliteSupport, -2)], &[Now(EliteSupport, -6), Loyal(-5)]),
                choose("Require asset declarations", "Make every official publish income and property.")
                    .only(VOTE).pay(20, 0).odds(50, Home, &[], &[Legit(8), Now(Administration, 3), Votes(6)], &[Now(LegislativeSupport, -7)]),
                choose("Rotate senior officials", "Move them to new regions every three years to prevent local networks.")
                    .only(CLOSED).pay(5, 0).does(&[Loyal(-3), Now(Administration, 2)]),
                choose("Transfer the official far away", "Bury the report and protect loyal allies.")
                    .does(&[Loyal(6), Now(EliteSupport, 5), Legit(-6), For(Income, -8, 1200)]),
            ]).echo(&[(Did("rus_deal"), "Business leaders recall your promise of equal rules for everyone.")]),
    ]),
    chain("rus_mountains", "War in the North Caucasus", Nation("RUS"), &[], &[
        step("general", "The Campaign in Chechnya", "mountains",
            "The army says that the war in the North Caucasus is almost won, but it has said so before. Losses continue on both sides. Mothers of conscripts are holding silent protests outside the defence ministry.",
            &[
                choose("Offer talks and an amnesty", "Negotiate with fighters who are willing to lay down their arms.")
                    .pay(25, 0).odds(45, Home, &[(Cool(At::Caucasus, 40), 8, "the region is calmer than before")], &[Unrest(-6), Legit(6), Now(Prestige, 4), Heat(At::Caucasus, -8)], &[Mood(Of::Security, -8), Now(Approval, -3)]).mark("rus_talks").then("ruins", 500, 900),
                choose("Rely on a local commander", "Pay a Chechen leader and his men to keep order in place of the army.")
                    .pay(5, 12).does(&[Unrest(-4), Legit(-4), Mood(Of::Security, -3), Mood(Of::Civic, -6)]).mark("rus_strongman").then("ruins", 500, 900),
                choose("Continue the offensive", "Seek a military victory at a high human cost.")
                    .does(&[Now(Army, -3), Mood(Of::Security, 7), Mood(Of::Civic, -8), Infamy(5), Heat(At::Caucasus, 8)]).then("ruins", 500, 900),
            ]),
        step("ruins", "Rebuilding Grozny", "buildings",
            "The fighting has stopped, and the Chechen capital lies in ruins. Money for reconstruction has left Moscow, but little of it has arrived. Residents still lack roofs, water and electricity.",
            &[
                choose("Pay the builders directly", "Send engineers and auditors along with the building materials.")
                    .pay(10, 20).does(&[Unrest(-6), Legit(5), Now(Administration, 1), People(Folk::Minorities, 6)]).then("chair", 800, 1300),
                choose("Send more money", "Trust the regional administration to spend it better this time.")
                    .pay(0, 12).odds(40, Desk, &[(Did("rus_talks"), 12, "local elders check the contractors")], &[Unrest(-6), People(Folk::Minorities, 5)], &[Legit(-4)]).then("chair", 800, 1300),
                choose("Announce that the work is done", "State television shows a few repaired streets.")
                    .does(&[Now(Approval, 1), Unrest(3), People(Folk::Minorities, -5)]).then("chair", 700, 1100),
            ]),
        step("chair", "Who Governs Chechnya?", "shield",
            "The republic has been calm for years, but its leader rules through his own armed force and ignores federal law. Schoolchildren grow up with his portrait in the classroom. Judges in Moscow ask whether the constitution applies there.",
            &[
                choose("Restore federal law", "Bring back independent courts, free elections and a public budget.")
                    .pay(20, 5).odds(50, Desk, &[(Did("rus_strongman"), -15, "the commander defends his power"), (Did("rus_talks"), 10, "elders were promised this")], &[Legit(8), Now(Administration, 2), With("all", 1)], &[Unrest(9), Mood(Of::Security, -4)]),
                choose("Continue the payments", "Buy calm with large subsidies and few questions.")
                    .pay(0, 14).does(&[Unrest(-4), Legit(-2)]),
                choose("Take no action", "Avoid a conflict and accept the abuses.")
                    .does(&[Legit(-4), Mood(Of::Civic, -5)]),
            ]),
    ]).driven(&[(Hot(At::Caucasus, 45), 10)]),
    chain("rus_transit", "Gas for Europe", Nation("RUS"), &[Over(G::Course, 1)], &[
        step("debt", "Ukraine's Gas Debt", "drop",
            "Most Russian gas for Europe crosses Ukraine, which pays a reduced price and is behind with its payments. The state gas company wants to charge a market price. The foreign ministry sees a chance to put pressure on Kyiv.",
            &[
                choose("Agree a gradual price rise", "Sign a long contract that both sides can afford.")
                    .pay(15, 0).does(&[For(Income, 8, 1600), Land("UKR", 5, 3), With("DEU", 5), Trust("DEU", 5)]).mark("rus_fair_gas").then("route", 700, 1100),
                choose("Cut supplies until they pay", "Reduce the flow in winter, at the risk of shortages in Western Europe.")
                    .odds(50, Abroad, &[], &[Now(Cash, 25), Land("UKR", 4, -8)], &[Land("UKR", -10, -8), With("DEU", -8), Trust("DEU", -10), Now(Prestige, -5)]).mark("rus_cut_gas").then("route", 500, 900),
                choose("Trade a discount for influence", "Forgive half the debt in return for political concessions.")
                    .does(&[For(Income, -6, 900), Land("UKR", 8, 0), Mood(Of::Business, -3)]).then("route", 700, 1100),
            ]),
        step("route", "New Pipeline Routes", "path",
            "Engineers have drawn up three routes for new pipelines: under the Baltic Sea, under the Black Sea, or east to China. Each would cost a great deal and shape trade for decades.",
            &[
                choose("Build under the Baltic Sea", "Deliver directly to Germany and avoid the transit countries.")
                    .pay(10, 25).odds(62, Abroad, &[(Did("rus_cut_gas"), -15, "Berlin remembers the winter cut"), (Likes("DEU", 15), 8, "good relations with Berlin")], &[For(Income, 18, 2200), With("DEU", 6), Land("POL", -5, 0)], &[Now(Cash, -10), With("DEU", -4)]).then("buyers", 900, 1400),
                choose("Build a line to China", "Cross thousands of kilometres of Siberia to reach a new market.")
                    .pay(15, 35).does(&[For(Income, 14, 2200), With("CHN", 10), Now(EnergyCapacity, 5)]).mark("rus_east").then("buyers", 900, 1400),
                choose("Repair the existing network", "Improve old pipes and keep the route through Ukraine.")
                    .pay(0, 8).does(&[Now(EnergyCapacity, 3), Land("UKR", 3, 2)]).then("buyers", 900, 1300),
                choose("Postpone any investment", "Save money while the network continues to age.")
                    .does(&[Now(EnergyCapacity, -4), With("DEU", -2)]).then("buyers", 800, 1200),
            ]),
        step("buyers", "New European Rules", "scroll",
            "The European Union no longer allows gas suppliers to own the pipelines as well. Some customers have begun to buy liquefied gas by ship. The state gas company must adapt or lose part of its market.",
            &[
                choose("Accept the new rules", "Give up the pipelines and keep long-term customers.")
                    .does(&[With("DEU", 7), With("FRA", 6), Trust("DEU", 8), Mood(Of::Business, -3), For(Income, 8, 1500)]),
                choose("Lobby European politicians", "Hire influential former statesmen to weaken the rules.")
                    .pay(20, 6).odds(45, Luck, &[(Did("rus_cut_gas"), -10, "the supply cut damaged trust")], &[For(Income, 14, 1500), Region("europe", 4)], &[Now(Prestige, -5), With("DEU", -8), With("FRA", -6), Infamy(4)]),
                choose("Find customers in Asia", "Shift exports away from Europe.")
                    .odds(50, Desk, &[(Did("rus_east"), 25, "the eastern pipeline is ready")], &[For(Income, 10, 1500), With("CHN", 6)], &[For(Income, -10, 800)]),
            ]).echo(&[(Did("rus_fair_gas"), "European customers praise the reliability of the contract with Kyiv.")]),
    ]).driven(&[(Dear(Good::Gas, 110), 8)]),
    chain("rus_villages", "A Shrinking Population", Nation("RUS"), &[Over(G::Course, 3)], &[
        step("census", "The Empty Villages", "people",
            "The census shows thousands of villages without a single resident. Few children are born, and many men die before they reach pension age. Doctors blame alcohol, poverty and poor health care.",
            &[
                choose("Tax alcohol and train doctors", "Accept short-term anger for better health in the long term.")
                    .does(&[Now(Approval, -4), Mood(Of::Professionals, 5), For(PublicMood, 2, 2400), Now(Cash, 8)]).mark("rus_sober").then("mothers", 900, 1300),
                choose("Pay families for second children", "Offer a grant for every child after the first.")
                    .pay(5, 20).does(&[People(Folk::Workers, 6), Mood(Of::Faith, 5), Votes(5)]).mark("rus_cradle").then("mothers", 900, 1300),
                choose("Close the empty villages", "Resettle the last residents and end costly services.")
                    .does(&[For(Income, 6, 1200), Mood(Of::Farmers, -7), Unrest(2)]).then("mothers", 800, 1200),
            ]),
        step("mothers", "Migrant Workers in Moscow", "users",
            "Builders from Tajikistan and Uzbekistan do much of the construction work in Moscow. Many live without papers in poor conditions. Employers need them, while parts of the public demand that they leave.",
            &[
                choose("Grant residence and schooling", "Offer legal status to workers and their families.")
                    .pay(15, 6).does(&[People(Folk::Minorities, 8), For(Income, 10, 2000), Votes(-6), Land("TJK", 6, 3), Land("UZB", 5, 2)]).mark("rus_papers").then("space", 900, 1400),
                choose("Issue yearly work permits", "Allow temporary work, with complicated procedures and long queues.")
                    .does(&[For(Income, 7, 1600), Now(Administration, -1), Land("UZB", 2, 0)]).then("space", 900, 1400),
                choose("Let the regions decide", "Each region sets its own number of foreign workers.")
                    .only(VOTE).does(&[Votes(3), For(Income, 5, 1200), Now(Administration, -1)]).then("space", 900, 1400),
                choose("State recruitment with barracks", "Bring in workers for fixed periods under strict control.")
                    .only(CLOSED).pay(0, 5).does(&[For(Income, 9, 1200), People(Folk::Minorities, -6), Infamy(2)]).then("space", 900, 1400),
                choose("Deport them before the vote", "Voters approve, and construction slows.")
                    .does(&[Votes(7), For(Income, -10, 700), Land("TJK", -6, -5), People(Folk::Minorities, -8)]).then("space", 900, 1400),
            ]),
        step("space", "Settling Siberia", "map",
            "Very few people live in the Russian east, and more leave every year. A governor proposes to give free land to anyone who stays for five years. Experts warn that land without roads and clinics will attract few settlers.",
            &[
                choose("Offer land, roads and clinics", "Invest in the services that new settlers need.")
                    .pay(10, 30).does(&[Now(FoodCapacity, 6), Plant(Good::Metals, 1), Legit(4)]),
                choose("Invite Asian investors", "Develop timber and farming with foreign money, against security concerns.")
                    .odds(60, Abroad, &[(Likes("CHN", 20), 10, "good relations with Beijing")], &[For(Income, 14, 1800), With("CHN", 6), With("JPN", 4)], &[Votes(-7), Mood(Of::Security, -5)]),
                choose("Offer only the land", "A cheap measure that few people may take up.")
                    .odds(35, Luck, &[(Did("rus_cradle"), 8, "young families need space"), (Did("rus_papers"), 8, "migrants are glad of the land")], &[Now(FoodCapacity, 4), Now(Approval, 2)], &[Now(Approval, -2)]),
            ]).echo(&[(Did("rus_sober"), "Life expectancy among men has begun to rise.")]),
    ]),
    chain("rus_fleet", "The Black Sea Fleet", Nation("RUS"), &[Over(G::Course, 7), Peace], &[
        step("lease", "The Lease on Sevastopol", "anchor",
            "The Black Sea Fleet is based at Sevastopol in Ukraine under a lease that will one day end. The admirals do not want to leave the harbour. The government must plan for the time after the agreement.",
            &[
                choose("Build a base at Novorossiysk", "Move the fleet to Russia's own coast, despite the cost and rougher weather.")
                    .pay(5, 30).does(&[Now(Navy, 3), Land("UKR", 6, 4), Trust("GBR", 5), Trust("FRA", 5), Mood(Of::Security, -3)]).mark("rus_own_port").then("day", 900, 1300),
                choose("Offer cheap gas for a new lease", "Negotiate a longer stay in return for lower prices.")
                    .pay(20, 10).odds(55, Abroad, &[(Did("rus_fair_gas"), 12, "Kyiv trusts your contracts"), (Did("rus_cut_gas"), -15, "Kyiv remembers the gas cut")], &[Land("UKR", 4, 0), Now(Readiness, 3)], &[Land("UKR", -6, 0), Now(Prestige, -3)]).then("day", 900, 1300),
                choose("Hand out Russian passports", "Build influence among residents in secret, in violation of Ukraine's sovereignty.")
                    .does(&[Land("UKR", -8, -12), Infamy(8), With("all", -3), Mood(Of::Security, 5), Now(Tension, 3)]).mark("rus_passports").then("day", 600, 1000),
            ]),
        step("day", "Navy Day in Sevastopol", "boat",
            "Russia and Ukraine celebrate their navies in the same bay on the same day. Last year the two ceremonies led to a dispute. This year you have been invited to attend.",
            &[
                choose("Attend as Ukraine's guest", "Show respect for the host country, although the generals disapprove.")
                    .pay(15, 0).does(&[Land("UKR", 10, 8), Now(Prestige, 4), Mood(Of::Security, -6), With("all", 1)]),
                choose("Stay in Moscow", "Send greetings and avoid a political statement.")
                    .does(&[Legit(1)]),
                choose("Give a speech on history", "Stress past Russian rule, which pleases voters and alarms Kyiv.")
                    .does(&[Votes(6), Mood(Of::Security, 5), Land("UKR", -8, -6), With("GBR", -4), With("USA", -4), Now(Tension, 2)]),
            ]).echo(&[
                (Did("rus_own_port"), "Half of the fleet has already moved to the new base at Novorossiysk."),
                (Did("rus_passports"), "Kyiv has protested formally against the distribution of Russian passports."),
            ]),
    ]),
    chain("rus_curse", "The Oil Boom", Nation("RUS"), &[Over(G::Course, 9)], &[
        step("windfall", "High Oil Revenue", "coins",
            "High oil prices have filled the state budget. The finance minister wants to save the surplus for difficult years. Governors and generals ask for new spending.",
            &[
                choose("Save it in a reserve fund", "Prepare for a fall in the price of oil.")
                    .does(&[For(Income, -8, 900), Mood(Of::Security, -4), Now(Administration, 1)]).mark("rus_fund").then("crash", 700, 1300),
                choose("Modernise the armed forces", "Buy new tanks and aircraft, which worries other states.")
                    .pay(5, 20).does(&[Now(Army, 4), Now(Air, 4), Plant(Good::Arms, 1), Now(Tension, 2)]).then("crash", 700, 1300),
                choose("Invest in new industries", "Fund research and electronics to depend less on oil.")
                    .pay(15, 25).odds(45, Desk, &[(Over(G::Science, 40), 10, "existing research success")], &[Science(100), Plant(Good::Electronics, 2)], &[Legit(-3)]).mark("rus_diversify").then("crash", 700, 1300),
            ]),
        step("crash", "The Oil Price Falls", "chart",
            "The price of oil has fallen sharply, and the budget is short of money. Ministries are cutting projects, and people fear for their savings. The government must decide how to limit the damage.",
            &[
                choose("Use the reserve fund", "Cover the deficit with savings, if there are any.")
                    .odds(30, Desk, &[(Did("rus_fund"), 45, "a well-filled reserve fund")], &[Now(Cash, 30), Legit(5), Now(Approval, 3)], &[Now(Approval, -4), Legit(-4)]),
                choose("Let the currency fall", "Exports become cheaper, and savers lose money.")
                    .odds(55, Home, &[(Did("rus_diversify"), 12, "exports other than oil")], &[For(Income, 12, 1200)], &[Now(Approval, -5), People(Folk::Pensioners, -7)]),
                choose("Cut public spending", "Reduce the budget and appeal to patriotism.")
                    .does(&[Now(Approval, -3), Legit(-2), Now(Cash, 10)]),
            ]),
    ]).driven(&[(Dear(Good::Oil, 115), 10)]),
];
