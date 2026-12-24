//! Britain, France and Germany.
//!
//! Background around 1 January 2000 the chains grow from: Britain had split and sold
//! its railways, stayed outside the euro, passed the peak of the North Sea and just
//! opened new assemblies in Edinburgh and Cardiff. France drew most of its electricity
//! from reactors, was shortening the working week and kept garrisons in Africa. Germany
//! was still paying for reunification, had close to four million unemployed, bought
//! much of its gas from Russia and was arguing about nuclear power. The rest is fiction.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    // ---- United Kingdom ----------------------------------------------------------
    chain("gbr_rail", "The Railways", Nation("GBR"), &[], &[
        step("cracks", "Hairline Cracks", "gear",
            "An engineer's report says thousands of rails have cracks finer than a hair. One company owns the track, others own the trains, a third set owns the excuses. The Transport Secretary asks who, exactly, is supposed to be ashamed.",
            &[
                choose("Slow every train until it is safe", "Forty miles an hour, for as long as it takes.")
                    .does(&[Now(Approval, -3), Legit(2), For(Income, -6, 180)]).mark("gbr_rail_slow").then("bill", 200, 380),
                choose("Take the track back", "One owner, one phone number, one very large cheque.")
                    .pay(20, 25).does(&[Mood(Of::Labour, 8), Mood(Of::Business, -6), Votes(6)]).mark("gbr_rail_own").then("bill", 240, 420),
                choose("Fine the company and keep running", "The cracks may hold. So may the headlines.")
                    .odds(55, Desk, &[(Over(G::Administration, 90), 5, "inspectors know the worst miles")], &[Now(Approval, 1)], &[Now(Approval, -5), Legit(-5), Mood(Of::Labour, -5)])
                    .then("bill", 160, 300),
            ]),
        step("bill", "The Timetable Nobody Believes", "clock",
            "Trains are full, late and dearer than flying to Spain. The industry has a plan: new track, new signals, and a figure the Treasury has written down twice to be sure.",
            &[
                choose("Build a fast line to the north", "A generation of engineers, and a tunnel under somebody's constituency.")
                    .pay(25, 40).does(&[For(Income, 8, 1800), Mood(Of::Business, 5), Votes(-4)]).mark("gbr_rail_fast").then("north", 700, 1100),
                choose("Mend what exists", "Signals, drains and points. No minister ever cut a ribbon on a drain.")
                    .pay(5, 15).does(&[Now(Administration, 1), For(PublicMood, 2, 900)]).then("north", 700, 1000),
                choose("Let the passengers vote for the board", "Eleven thousand candidates, all of them in the first carriage.")
                    .only(VOTE).pay(10, 0).does(&[Votes(6), Legit(3), Now(EliteSupport, -3)]).then("north", 600, 900),
                choose("Appoint a commissioner for punctuality", "The clocks are corrected first.")
                    .only(CLOSED).pay(5, 0).does(&[Loyal(3), Now(Administration, 1), Mood(Of::Labour, -4)]).then("north", 600, 900),
                choose("Raise fares and leave it to the market", "Passengers will pay. They have no other train.")
                    .does(&[Now(Cash, 8), People(Folk::Clerks, -4), Now(Approval, -2)]).then("north", 600, 900),
            ]).echo(&[
                (Did("gbr_rail_own"), "This time the angry letters come straight to you: the track has only one owner."),
                (Did("gbr_rail_slow"), "Nobody has died on the line since the slow year, which is the sort of success nobody celebrates."),
            ]),
        step("north", "Platform Nine, Leeds", "path",
            "A cabinet away-day travels by train, which is somebody's idea of courage. It arrives. The question over the sandwiches is what the railway is for: profit, votes, or getting people to work.",
            &[
                choose("Promise the north its own network", "Link the old mill towns to each other, not only to London.")
                    .pay(15, 20).does(&[Votes(10), Mood(Of::Labour, 5), Plant(Good::Vehicles, 1)]),
                choose("Let cities run their own trains", "They know which line matters. They can also take the blame.")
                    .does(&[Legit(3), Mood(Of::Civic, 5), Now(LegislativeSupport, -2)]),
                choose("Declare victory and catch the train home", "It leaves at 17:04, in theory.")
                    .odds(45, Desk, &[(Did("gbr_rail_fast"), 20, "the fast line is ahead of schedule"), (Did("gbr_rail_own"), 5, "one owner can be told what to do")], &[Now(Approval, 3), Now(Prestige, 2)], &[Now(Approval, -3)]),
            ]),
    ]),
    chain("gbr_pound", "The Pound and the Continent", Nation("GBR"), &[Peace], &[
        step("tests", "Five Clever Tests", "coins",
            "Twelve neighbours are giving up their money for a common one. The Treasury has drawn up tests so clever that nobody can say whether Britain has passed. Half the cabinet wants in, half wants out, and both halves brief the papers.",
            &[
                choose("Prepare to join", "Convert the tills, warm up the voters, ignore the front pages.")
                    .pay(20, 5).does(&[With("DEU", 6), With("FRA", 6), Mood(Of::Business, 5), Votes(-8)]).mark("gbr_euro_in").then("vote", 400, 700),
                choose("Rule it out for good", "The coins keep the shape they have, and that is that.")
                    .does(&[Votes(6), With("DEU", -4), With("FRA", -4), Mood(Of::Business, -4)]).mark("gbr_euro_out").then("club", 700, 1100),
                choose("Wait for the results of the tests", "They will be ready when they are ready.")
                    .does(&[Now(LegislativeSupport, -1), Now(Influence, 5)]).then("club", 600, 1000),
            ]),
        step("vote", "Ask the Question", "megaphone",
            "The referendum is set and the campaign has gone the way campaigns go: one side is selling bargains, the other is selling history. Your own backbenchers are selling both.",
            &[
                choose("Campaign on prosperity", "Mortgages, exports and a very dull leaflet.")
                    .pay(20, 3).odds(42, Circle, &[(Happy(Of::Business, 60), 8, "business pays for the posters"), (Over(G::Approval, 60), 6, "people trust you this year")],
                        &[For(Income, 14, 1800), With("DEU", 12), With("FRA", 12), Now(Prestige, 5)], &[Legit(-6), Votes(-15), Now(Prestige, -4)]).then("club", 700, 1000),
                choose("Stay above the fray", "Let the people decide, and let somebody else lose.")
                    .odds(30, Luck, &[(Over(G::Approval, 60), 6, "people trust you this year")],
                        &[For(Income, 14, 1800), With("DEU", 10), With("FRA", 10)], &[Now(Prestige, -4), Votes(-5)]).then("club", 700, 1000),
                choose("Call it off", "A sterling crisis would be a fine excuse, if one were available.")
                    .does(&[Legit(-4), Votes(-6), With("DEU", -5), With("FRA", -5)]).then("club", 700, 1000),
            ]),
        step("club", "A Seat Near the Door", "house",
            "The continent has drawn up a new rule book for banks, borders and bananas, and Britain is asked to sign. Your chief whip has counted the rebels. They have formed a club, with a tie.",
            &[
                choose("Sign, and win exceptions", "In the room, slightly sideways.")
                    .pay(25, 0).odds(55, Abroad, &[(Did("gbr_euro_in"), 12, "Britain kept its word on the currency"), (Did("gbr_euro_out"), -6, "the neighbours remember the last no")],
                        &[Now(Influence, 10), For(Income, 8, 1400), With("FRA", 5), With("DEU", 5)], &[Votes(-8), With("FRA", -4)]),
                choose("Refuse, loudly", "Sovereignty polls well. Customs forms do not, but they come later.")
                    .does(&[Votes(10), With("FRA", -10), With("DEU", -10), For(Income, -6, 1000), Mood(Of::Faith, 4)]),
                choose("Let Parliament talk until autumn", "It has nowhere else to be.")
                    .does(&[Now(LegislativeSupport, -4), Legit(1)]),
            ]),
    ]).driven(&[(Likes("DEU", 20), 5)]),
    chain("gbr_north_sea", "The Last Easy Oil", Nation("GBR"), &[Over(G::Years, 1)], &[
        step("peak", "Past the Peak", "drop",
            "The North Sea has paid for a quarter of a century of British politics. The petroleum engineers have brought a chart. It goes up, it goes flat, and then the chart has the good manners to stop.",
            &[
                choose("Tax the last good years hard", "It is our oil, and we should have thought of this in 1980.")
                    .does(&[For(Income, 14, 900), Mood(Of::Business, -6), Plant(Good::Oil, -1)]).mark("gbr_sea_taxed").then("rigs", 900, 1400),
                choose("Cut the tax and drain the small fields", "Every last barrel, including the ones that need persuading.")
                    .pay(5, 10).does(&[Plant(Good::Oil, 1), Mood(Of::Business, 5), Mood(Of::Civic, -3)]).mark("gbr_sea_drained").then("rigs", 900, 1400),
                choose("Put a share aside for later", "Norway did. We do not like to talk about Norway.")
                    .pay(15, 0).does(&[For(Income, -5, 700), Legit(3)]).mark("gbr_sea_fund").then("rigs", 1000, 1500),
            ]),
        step("rigs", "Iron in the Water", "anchor",
            "Four hundred steel platforms stand in the grey water and nobody has budgeted for taking them down. The unions in Aberdeen would like to know what a rig welder does next.",
            &[
                choose("Turn the yards to wind", "The same welders, the same weather, a different tower.")
                    .pay(15, 25).does(&[Now(EnergyCapacity, 6), Plant(Good::Steel, 1), Mood(Of::Labour, 6)]).then("winter", 700, 1100),
                choose("Make the companies pay for all of it", "They made the mess and most of the money.")
                    .odds(50, Desk, &[(Did("gbr_sea_taxed"), -10, "they say you have already had their money")], &[Now(Cash, 10), Mood(Of::Civic, 5)], &[Now(Cash, -8), Mood(Of::Business, -6)]).then("winter", 700, 1100),
                choose("A cross-party deal that outlives you", "Nobody gets the credit. That is why it might last.")
                    .only(VOTE).pay(20, 0).does(&[Now(LegislativeSupport, 5), Now(EnergyCapacity, 5), Legit(3)]).then("winter", 600, 1000),
                choose("Order the companies to do it by spring", "They ask which spring. You tell them.")
                    .only(CLOSED).does(&[Now(EnergyCapacity, 3), Mood(Of::Business, -7), Loyal(2)]).then("winter", 600, 1000),
                choose("Leave them standing as reefs", "The fish have not complained.")
                    .does(&[Mood(Of::Civic, -5), Now(Approval, -1)]).then("winter", 600, 1000),
            ]).echo(&[(Did("gbr_sea_fund"), "The savings fund would cover part of it, if anyone dares open the jar.")]),
        step("winter", "Eleven Days of Gas", "fire",
            "A long frost, a broken pipeline and storage for eleven days. For the first time in your career you know the name of the man who runs the terminal in Norfolk.",
            &[
                choose("Buy whatever is on the water", "Tankers turn round for money. They turn round again for more.")
                    .pay(0, 15).does(&[Now(Approval, 2)]),
                choose("Ration industry first", "Homes stay warm, furnaces go cold.")
                    .does(&[Mood(Of::Business, -8), Mood(Of::Labour, -3), Now(Approval, 1), For(Income, -8, 120)]),
                choose("Sign a long contract with Norway", "They have been saving for this phone call.")
                    .pay(15, 5).does(&[Now(EnergyCapacity, 5), Land("NOR", 5, 0)]),
            ]),
    ]).driven(&[(Dear(Good::Oil, 115), 10)]),
    chain("gbr_union", "Four Nations, One Kingdom", Nation("GBR"), &[Over(G::Years, 4)], &[
        step("edinburgh", "A Letter from Edinburgh", "flag",
            "The assembly in Edinburgh was meant to end the argument about independence. It has given it a debating chamber, a budget and a press office. The letter on your desk asks for more of everything, politely.",
            &[
                choose("Offer taxes and powers", "If they spend it, let them raise it.")
                    .pay(15, 0).does(&[Legit(4), Votes(-3), Mood(Of::Civic, 5), Mood(Of::CivilService, -4)]).mark("gbr_powers").then("street", 700, 1100),
                choose("Agree to a vote, on your terms", "One question, one answer, once in a generation.")
                    .does(&[Now(Prestige, 2), Unrest(4)]).mark("gbr_vote").then("ballot", 400, 650),
                choose("The matter is closed", "It says so in the file marked open.")
                    .does(&[Unrest(5), Votes(4), Legit(-2)]).then("street", 500, 800),
            ]),
        step("ballot", "The Longest Count", "scroll",
            "Turnout is the highest in living memory. In the last week the polls have closed up and three party leaders have discovered a love of porridge.",
            &[
                choose("Offer everything short of the door", "Taxes, trains, tuition. The clerks are still typing.")
                    .pay(20, 5).odds(68, Home, &[(Happy(Of::Labour, 55), 5, "working towns are content")], &[Legit(8), Now(Prestige, 4)], &[Legit(-12), Now(Prestige, -12), Unrest(8)]).then("street", 700, 1000),
                choose("Warn them about the money", "Pensions, the pound and a chart in red.")
                    .odds(62, Circle, &[(Over(G::Approval, 58), 6, "your word still counts"), (Under(G::Approval, 45), -8, "they would like to be rid of you in particular")], &[Legit(4)], &[Legit(-12), Now(Prestige, -12), Unrest(8)]).then("street", 700, 1000),
                choose("Say it is for them to decide", "It is. That does not stop your ministers from fainting.")
                    .odds(56, Luck, &[], &[Legit(6), Mood(Of::Civic, 6)], &[Legit(-9), Now(Prestige, -10)]).then("street", 700, 1000),
            ]),
        step("street", "The Unwritten Constitution", "book",
            "Wales wants what Scotland has, Northern Ireland wants its assembly to outlast the winter, and an English county has asked, in a very English way, who speaks for it.",
            &[
                choose("Write it all down at last", "Eight hundred years of custom, in one document, by Easter.")
                    .pay(30, 2).odds(50, Home, &[(Did("gbr_powers"), 12, "the powers already moved without disaster")], &[Legit(8), Mood(Of::Civic, 8), For(InfluenceGain, 15, 1500)], &[Now(LegislativeSupport, -6), Legit(-3)]),
                choose("Give each nation a seat in the cabinet room", "A longer table and better biscuits.")
                    .pay(10, 0).does(&[Legit(4), Now(Administration, -1), Unrest(-4)]),
                choose("Muddle through", "It has a better record than most constitutions.")
                    .does(&[Unrest(2), Now(Influence, 5)]),
            ]),
    ]),
    chain("gbr_ward", "The Waiting List", Nation("GBR"), &[Over(G::Years, 9)], &[
        step("list", "Bed Forty-Three", "medic",
            "The health service was built for a country that died at sixty-eight. Patients now arrive at ninety, with four illnesses and a sense of humour. A photograph of an old man on a trolley has been on every breakfast table.",
            &[
                choose("A penny on tax for the wards", "Say what it is for, and then really spend it there.")
                    .does(&[Votes(-4), Legit(4), For(PublicMood, 3, 1200), Mood(Of::Business, -3)]).mark("gbr_penny").then("winter", 500, 900),
                choose("Pay private hospitals to clear the queue", "Fast, tidy and explosive.")
                    .pay(5, 15).does(&[Now(Approval, 2), Mood(Of::Labour, -7), Mood(Of::Business, 5)]).then("winter", 500, 900),
                choose("Set targets", "Nobody shall wait longer than four hours, or be counted if they do.")
                    .odds(45, Desk, &[], &[Now(Approval, 3), Now(Administration, 1)], &[Legit(-4), Mood(Of::Professionals, -6)]).then("winter", 500, 800),
            ]),
        step("winter", "Who Looks After Mother?", "heart",
            "The wards are full of people who are well enough to leave and have nowhere to go. Care homes are closing, daughters are giving up work, and every party has a plan it is afraid to publish.",
            &[
                choose("Fund care for everyone", "The house stays in the family. The bill goes to the state.")
                    .pay(20, 35).does(&[People(Folk::Pensioners, 8), Votes(12), Legit(3)]),
                choose("Let care be paid from the estate", "Fair on paper. On a poster it is called a tax on dying.")
                    .odds(40, Home, &[(Did("gbr_penny"), 8, "people saw the last tax reach the wards")], &[For(Income, 12, 1500), Legit(3)], &[Votes(-14), People(Folk::Pensioners, -6)]),
                choose("Appoint a royal commission", "It will report after the election. That is its chief merit.")
                    .does(&[Legit(-2), People(Folk::Pensioners, -3)]),
            ]),
    ]).driven(&[(Under(G::Approval, 50), 8)]),
    // ---- France ------------------------------------------------------------------
    chain("fra_hours", "Thirty-Five Hours", Nation("FRA"), &[], &[
        step("law", "The Friday Question", "clock",
            "The working week is being cut to thirty-five hours. The idea is that shorter weeks make more jobs. Employers have found that they mostly make shorter weeks. Bakers, nurses and lorry drivers all write to ask if the law means them.",
            &[
                choose("Apply it to everyone", "A right is a right, also on the night shift.")
                    .pay(5, 15).does(&[Mood(Of::Labour, 8), Mood(Of::Business, -8), People(Folk::Workers, 5)]).mark("fra_hours_all").then("wards", 400, 700),
                choose("Let small firms bargain it away", "A principle with a side door.")
                    .does(&[Mood(Of::Business, 5), Mood(Of::Labour, -5), For(Income, 5, 700)]).mark("fra_hours_soft").then("wards", 400, 700),
                choose("Scrap it before it starts", "Expect company. It will be walking down the boulevard with banners.")
                    .pay(20, 0).odds(40, Home, &[(Happy(Of::Labour, 60), 8, "the unions are in a good mood")], &[For(Income, 12, 1400), Mood(Of::Business, 8)], &[Unrest(10), Mood(Of::Labour, -12), Now(Approval, -4)]).then("wards", 400, 700),
            ]),
        step("wards", "Too Many Hours, Not Enough Hands", "medic",
            "The hospitals have saved up two million hours of days off that nobody can take. The nurses have done the sum. They have done it on a bedsheet and hung it from a window opposite the ministry.",
            &[
                choose("Hire", "The honest answer, and the dear one.")
                    .pay(0, 25).does(&[Mood(Of::Professionals, 8), For(PublicMood, 2, 900)]).then("century", 700, 1100),
                choose("Buy the hours back", "Cash instead of Fridays.")
                    .pay(5, 12).odds(60, Desk, &[(Did("fra_hours_soft"), 10, "the law already allows exceptions")], &[Now(Approval, 2)], &[Mood(Of::Professionals, -8), Unrest(4)]).then("century", 700, 1000),
                choose("Settle it with the unions over one long night", "Three packets of coffee, two of them thrown.")
                    .only(VOTE).pay(15, 0).odds(55, Circle, &[], &[Mood(Of::Labour, 8), Votes(6)], &[Unrest(5), Votes(-4)]).then("century", 600, 900),
                choose("Requisition the doctors", "A letter with a stamp. It is signed at three in the morning, like everything on that ward.")
                    .only(CLOSED).does(&[Mood(Of::Professionals, -9), Legit(-3), Loyal(3)]).then("century", 600, 900),
                choose("Praise their dedication", "Warmly, and from a distance.")
                    .does(&[Mood(Of::Professionals, -9), Unrest(3)]).then("century", 600, 900),
            ]),
        step("century", "Work More, Work Less", "scales",
            "A decade of statistics has settled nothing. Productivity by the hour is among the best in the world. So is the number of people without a job. Every economist in Paris has a chart and a chair on television.",
            &[
                choose("Trade hours for wages, branch by branch", "Three hundred negotiations, each with its own lunch.")
                    .pay(20, 0).odds(55, Home, &[(Did("fra_hours_all"), -5, "nobody gives back a Friday")], &[For(Income, 12, 1600), Mood(Of::Labour, 4), Mood(Of::Business, 5)], &[Mood(Of::Labour, -6), Unrest(4)]),
                choose("Defend the week as it is", "France did not invent the weekend. It perfected it.")
                    .does(&[Mood(Of::Labour, 8), Now(Prestige, 2), Mood(Of::Business, -6)]),
                choose("Cut taxes on low wages instead", "Expensive, quiet, and it works a little.")
                    .pay(0, 20).does(&[For(Income, 9, 1500), People(Folk::Precarious, 5)]),
            ]),
    ]),
    chain("fra_ring_road", "The Other Side of the Ring Road", Nation("FRA"), &[Over(G::Years, 2)], &[
        step("towers", "The Lift Has Been Broken Since March", "buildings",
            "The housing estates beyond the ring road were built for the workers of factories that have closed. The Interior Minister talks about order. The mayor of one of them talks about a lift that has been broken since March.",
            &[
                choose("Pull down the towers, build streets", "Dynamite first, then something with a front door.")
                    .pay(15, 35).does(&[People(Folk::Precarious, 6), People(Folk::Minorities, 6)]).mark("fra_streets").then("night", 700, 1100),
                choose("Police who know the names", "Officers who play football on Tuesdays and still take notes.")
                    .pay(5, 10).does(&[Legit(3), Mood(Of::Security, -4), People(Folk::Minorities, 4)]).mark("fra_names").then("night", 600, 1000),
                choose("Send more vans", "They are visible from the motorway, which is the point.")
                    .does(&[Mood(Of::Security, 6), Votes(5), People(Folk::Minorities, -7)]).then("night", 500, 800),
            ]),
        step("night", "A Bad Night in the Suburbs", "fire",
            "A police car and a motorbike have collided. A teenager is in intensive care and nobody agrees on what happened. By midnight cars are burning in eleven towns. By morning you have a statement in front of you with a blank where the verb should be.",
            &[
                choose("Go there yourself, tonight", "No cameras. There will be cameras.")
                    .odds(55, Home, &[(Did("fra_streets"), 12, "people there have seen builders, not only police"), (Did("fra_names"), 15, "the local officers are trusted")], &[Legit(6), Unrest(-6), Now(Approval, 3)], &[Unrest(5), Now(Approval, -3)]).then("school", 700, 1100),
                choose("Open an independent inquiry", "Slow, plain and on the record.")
                    .pay(10, 0).does(&[Legit(4), Mood(Of::Security, -7), Unrest(-3)]).then("school", 700, 1100),
                choose("Declare an emergency", "Curfews at nine. Order by Sunday, resentment by spring.")
                    .does(&[Unrest(-5), Mood(Of::Security, 6), People(Folk::Minorities, -9), Legit(-3), With("all", -1)]).then("school", 700, 1100),
            ]),
        step("school", "Liberty, Equality, Postcode", "graduation",
            "A study sends out two thousand identical job applications with different addresses. The results are not identical. The Republic does not count its citizens by origin, so it has learned this from a sociologist with a stapler.",
            &[
                choose("Applications without names or addresses", "A small, awkward, sensible law.")
                    .pay(15, 0).does(&[People(Folk::Minorities, 7), Mood(Of::Business, -4), Legit(3)]),
                choose("The best schools take the best from every estate", "Seats have to come from somewhere, and somewhere has parents.")
                    .pay(5, 8).odds(60, Desk, &[(Did("fra_streets"), 8, "families have started to stay")], &[Science(40), People(Folk::Minorities, 6), Now(Prestige, 2)], &[Mood(Of::Professionals, -7)]),
                choose("A national debate, with a question box in every town hall", "Two million slips of paper, and one of them is a recipe.")
                    .only(VOTE).pay(10, 2).does(&[Votes(7), Mood(Of::Civic, 5), Legit(2)]),
                choose("Assign the places by decree", "The best school in Paris has a new catchment area. It has a new headmaster, too.")
                    .only(CLOSED).does(&[People(Folk::Minorities, 6), Now(EliteSupport, -5), Loyal(-2)]),
                choose("The law is already colour-blind", "That is what the sociologist was saying.")
                    .does(&[People(Folk::Minorities, -5), Votes(3)]),
            ]),
    ]).driven(&[(Over(G::Unrest, 25), 10)]),
    chain("fra_reactors", "The Nuclear Bargain", Nation("FRA"), &[Over(G::Years, 1)], &[
        step("ageing", "All Born in the Same Decade", "atom",
            "Three quarters of the nation's light comes from reactors, nearly all built in one great hurry. They will therefore all grow old in one great hurry. The utility has brought a plan, a cake and a model with a removable roof.",
            &[
                choose("Order the next generation now", "Bigger, safer, and the first of its kind. Those three words should worry you.")
                    .pay(20, 40).does(&[Plant(Good::Machinery, 1), Now(Prestige, 3)]).mark("fra_new_reactor").then("concrete", 900, 1400),
                choose("Keep the old ones going another twenty years", "New steam generators, old foundations.")
                    .pay(5, 18).does(&[Now(EnergyCapacity, 4), Mood(Of::Civic, -5)]).mark("fra_old_reactors").then("concrete", 900, 1300),
                choose("Start replacing them with wind and sun", "The fishermen object to the first and the farmers to the second.")
                    .pay(15, 22).does(&[Mood(Of::Civic, 8), Mood(Of::Labour, -4), Now(EnergyCapacity, 3)]).mark("fra_green").then("concrete", 900, 1300),
                choose("Decide in the next parliament", "They are only middle-aged.")
                    .does(&[Now(LegislativeSupport, 1), Now(EnergyCapacity, -3)]).then("concrete", 800, 1200),
            ]),
        step("concrete", "The Weld in Row Nine", "gear",
            "An inspector has found something she does not like in a pipe she is not supposed to doubt. It could be nothing. If it is not nothing, a third of the fleet has the same pipe.",
            &[
                choose("Shut them all down and look", "In January.")
                    .does(&[Legit(5), Now(EnergyCapacity, -4), Now(Approval, -3), Mood(Of::Civic, 6)]).then("export", 700, 1100),
                choose("Check them one by one", "Reasonable, provided the pipe is reasonable too.")
                    .odds(72, Desk, &[(Did("fra_old_reactors"), -8, "the oldest units carry the most wear")], &[Now(Administration, 1)], &[Now(EnergyCapacity, -9), Legit(-7), Now(Approval, -4)]).then("export", 700, 1100),
                choose("Ask her to rewrite the report", "She has kept a copy.")
                    .odds(35, Luck, &[], &[Now(Influence, 5)], &[Legit(-10), Mood(Of::Civic, -10), Mood(Of::Professionals, -6)]).then("export", 700, 1100),
            ]),
        step("export", "A Client with Cash", "handshake",
            "Foreign ministers keep visiting the control rooms and asking what one costs. Your engineers want to sell. Your diplomats have drawn up a list of customers and then quietly shortened it.",
            &[
                choose("Sell to anyone who signs the inspections", "Forty years of fuel, spare parts and friendship.")
                    .odds(58, Abroad, &[(Did("fra_new_reactor"), 12, "the new model actually runs"), (Did("fra_green"), -8, "buyers ask why you are leaving")], &[For(Income, 16, 1600), Now(Prestige, 5), Region("middle_east", 3)], &[Now(Cash, -12), Now(Prestige, -3)]),
                choose("Sell only to neighbours", "Cables are safer than cargo.")
                    .does(&[Region("europe", 4), For(Income, 6, 1400), With("DEU", 4)]),
                choose("Keep it at home", "The lights are on. That was the idea.")
                    .does(&[Now(EnergyCapacity, 3), Mood(Of::Civic, 3)]),
            ]),
    ]),
    chain("fra_africa", "Old Friends in Africa", Nation("FRA"), &[Peace], &[
        step("palace", "The President Telephones at Night", "globe",
            "A West African president, thirty years in power and a guest at every inauguration since, reports shooting near the airport. He has the private number of your predecessor's predecessor. He would like some paratroopers.",
            &[
                choose("Send the garrison to the palace", "It has happened before. That is both the argument for it and the argument against it.")
                    .odds(65, Force, &[], &[Region("africa", 5), Now(Influence, 10)], &[Region("africa", -5), Now(Prestige, -6), Legit(-4)]).mark("fra_paras").then("base", 700, 1100),
                choose("Protect civilians, take no side", "Evacuate the French, guard the hospital, stay off the radio.")
                    .pay(10, 5).does(&[Now(Prestige, 3), With("all", 1), Land("CIV", 3, 6)]).then("base", 700, 1100),
                choose("Let the phone ring", "A new age begins with a ringing phone.")
                    .does(&[Region("africa", -3), Legit(2), Mood(Of::Civic, 4), Mood(Of::Security, -4)]).mark("fra_silence").then("base", 700, 1100),
            ]),
        step("base", "What Are the Barracks For?", "shield",
            "The defence review has reached the African garrisons. The generals call them a reach no other European has. The young people outside the fence call them something shorter.",
            &[
                choose("Close them, train African peacekeepers", "Leave before being asked. It is the rarest exit in diplomacy.")
                    .pay(15, 8).does(&[Region("africa", 5), With("ZAF", 8), Mood(Of::Security, -7), Now(Readiness, -2)]).then("coin", 800, 1200),
                choose("Keep one base and a treaty anyone can read", "The secret clauses go in the shredder.")
                    .pay(10, 0).does(&[Legit(4), Region("africa", 2)]).then("coin", 800, 1200),
                choose("Stay everywhere", "Influence does not travel by post.")
                    .odds(45, Abroad, &[(Did("fra_paras"), -10, "people remember the night at the palace")], &[Region("africa", 6), Now(Readiness, 3)], &[Region("africa", -7), Now(Prestige, -4)]).then("coin", 800, 1200),
            ]),
        step("coin", "The Franc That Outlived the Franc", "coins",
            "Fourteen African countries still use a currency tied to yours. Their finance ministers love the stability. Their students have made banners about it. A delegation arrives with a proposal and very good coffee.",
            &[
                choose("Help them make it their own", "New name, new bank, no French seat on the board.")
                    .pay(20, 6).does(&[Region("africa", 7), Now(Prestige, 4), With("all", 1)]),
                choose("Keep the guarantee and the seat", "Whoever pays for the anchor steers a little.")
                    .does(&[For(Income, 5, 1200), Region("africa", -3)]),
                choose("Walk away from it", "Clean hands, frightened markets.")
                    .does(&[Region("africa", -5), Now(Cash, 6), Land("SEN", -4, -6)]),
            ]).echo(&[(Did("fra_silence"), "They mention, without heat, the night the telephone was not answered.")]),
    ]),
    chain("fra_sixty", "The Age of Sixty", Nation("FRA"), &[Over(G::Years, 8)], &[
        step("sum", "A Sum on a Napkin", "hourglass",
            "In 1960 four workers paid for each pensioner. Soon it will be fewer than two. The Budget Minister has shown the sum to three predecessors, all of whom praised the handwriting and are no longer in office.",
            &[
                choose("Raise the age, step by step", "Four months a year. The first four are the loudest.")
                    .pay(20, 0).does(&[Mood(Of::Labour, -10), Unrest(6), For(Income, 14, 2000)]).mark("fra_age").then("strike", 60, 140),
                choose("Raise contributions instead", "Everybody pays a little, mostly the young.")
                    .does(&[Mood(Of::Business, -6), For(Income, 7, 1500), People(Folk::Students, -4)]).then("strike", 500, 800),
                choose("Order another report", "It will be the sixth. They look well together on the shelf.")
                    .does(&[Legit(-2), For(Income, -5, 1500)]).then("strike", 600, 900),
            ]),
        step("strike", "No Trains, No Bins, No Cheese", "fist",
            "The country has stopped. It is good at this. Rubbish is up to the first-floor windows, strangers are sharing cars and politics, and a poll finds that most people support both the reform and the strike.",
            &[
                choose("Hold firm", "Wait for the snow and the overdrafts.")
                    .odds(45, Circle, &[(Did("fra_age"), -5, "the law touches everyone at once"), (Happy(Of::Labour, 50), 10, "the unions are not united")], &[For(Income, 10, 1800), Legit(3), Now(Prestige, 2)], &[Now(Approval, -6), Unrest(10), Legit(-5)]),
                choose("Spare those who started work at sixteen", "Bricklayers and butchers go first, deputies last.")
                    .pay(15, 10).does(&[Mood(Of::Labour, 7), Unrest(-6), Legit(3)]),
                choose("Withdraw it with dignity", "There is no dignity available. Withdraw it anyway.")
                    .does(&[Now(Approval, 2), Unrest(-8), Legit(-4), Mood(Of::Business, -6)]),
            ]),
    ]).driven(&[(Over(G::Debt, 60), 8)]),
    // ---- Germany -----------------------------------------------------------------
    chain("deu_east", "The Eastern Bill", Nation("DEU"), &[], &[
        step("letter", "Ten Years Later", "house",
            "The motorways in the east are perfect. The young people have used them to leave. A mayor near the Polish border writes that he has a new swimming pool, a new bypass and eleven children in the first grade.",
            &[
                choose("Another ten years of transfers", "Unity costs what it costs, and it is paid in monthly instalments.")
                    .pay(5, 25).does(&[People(Folk::Workers, 5), Legit(4), Votes(4)]).mark("deu_solid").then("works", 600, 1000),
                choose("Pick six cities and bet on them", "Lighthouses, says the ministry. The dark in between has noticed.")
                    .pay(15, 15).does(&[Science(40), Plant(Good::Electronics, 1), People(Folk::Precarious, -4)]).mark("deu_lights").then("works", 600, 1000),
                choose("The east must stand on its own feet", "Said in Stuttgart, heard in Schwerin.")
                    .does(&[For(Income, 6, 900), Unrest(4), People(Folk::Precarious, -6)]).then("works", 500, 900),
            ]),
        step("works", "The Chip Factory on the Elbe", "cpu",
            "A foreign company would like to build a plant with clean rooms and three thousand jobs, near a town famous for losing three thousand jobs. It has asked for a subsidy that Brussels will call a mistake.",
            &[
                choose("Pay it", "And hang the bill next to the jobs.")
                    .pay(5, 20).odds(65, Desk, &[(Did("deu_lights"), 15, "the university next door is already good")], &[Plant(Good::Electronics, 2), Now(Approval, 2)], &[Now(Approval, -3), Mood(Of::Business, -4)]).then("ballot", 800, 1200),
                choose("Offer training, not cash", "They came for the engineers anyway, or so they said at dinner.")
                    .pay(0, 5).odds(45, Desk, &[(Did("deu_lights"), 12, "the university next door is already good")], &[Plant(Good::Electronics, 2)], &[People(Folk::Workers, -3)]).then("ballot", 800, 1200),
                choose("Follow the rules", "They build it in Ireland.")
                    .does(&[With("FRA", 3), People(Folk::Precarious, -4)]).then("ballot", 700, 1100),
            ]),
        step("ballot", "A Quiet Kind of Anger", "megaphone",
            "It is not poverty, say the researchers who drive over. The houses are painted. It is the feeling that every boss, judge and television host comes from somewhere else. People have begun to vote accordingly.",
            &[
                choose("Move ministries east", "Desks, civil servants and their grumbling spouses.")
                    .pay(20, 10).does(&[Legit(5), Mood(Of::CivilService, -7), People(Folk::Precarious, 6)]),
                choose("Listen, in forty town halls", "Bring no slides.")
                    .pay(5, 1).odds(58, Home, &[(Did("deu_solid"), 10, "the money kept coming")], &[Votes(8), Legit(4), Unrest(-4)], &[Votes(-5), Now(Approval, -2)]),
                choose("Lower expectations", "The blossoming landscapes were a figure of speech.")
                    .does(&[Votes(-6), Unrest(4)]),
            ]),
    ]),
    chain("deu_queue", "Four Million Letters", Nation("DEU"), &[Under(G::Years, 14)], &[
        step("office", "Room 214, Take a Number", "people",
            "Close to four million people are looking for work, and the office that should find it has ninety thousand staff, most of whom are looking for a form. An auditor has discovered that the success figures were, in his word, generous.",
            &[
                choose("Tear up the system", "Lower benefits, looser rules, faster offices, furious friends.")
                    .pay(25, 0).does(&[Mood(Of::Labour, -12), Mood(Of::Business, 9), Votes(-12), For(Income, 12, 2200)]).mark("deu_reform").then("monday", 200, 400),
                choose("A pact between unions and employers", "Everyone gives a little. Everyone checks who gave less.")
                    .pay(20, 5).odds(48, Home, &[(Happy(Of::Labour, 55), 8, "the unions trust you"), (Happy(Of::Business, 55), 8, "employers trust you")], &[For(Income, 10, 1800), Legit(4)], &[Legit(-2), Mood(Of::Business, -4)]).then("monday", 500, 800),
                choose("A commission with the opposition in it", "If it goes wrong it belongs to everyone.")
                    .only(VOTE).pay(15, 0).does(&[Now(LegislativeSupport, 5), For(Income, 6, 1200), Votes(-2)]).then("monday", 500, 800),
                choose("Assign everyone a job", "The unemployment rate falls to nought by Friday. Productivity follows on Monday.")
                    .only(CLOSED).pay(0, 12).does(&[People(Folk::Precarious, 5), For(Income, -8, 1200), Loyal(4)]).then("monday", 500, 800),
                choose("Fire the head of the office", "A clean sweep, limited to one man.")
                    .does(&[Now(Approval, 1), For(Income, -4, 900)]).then("monday", 500, 800),
            ]),
        step("monday", "The Marches Return", "fist",
            "They are marching again, in cities that once marched against a wall. The organisers know exactly what the comparison does to you.",
            &[
                choose("Stay the course and explain it badly", "It is the only way it can be explained.")
                    .odds(50, Circle, &[(Did("deu_reform"), 6, "the first jobs are appearing")], &[Legit(4), For(Income, 8, 1500)], &[Votes(-10), Unrest(8)]).then("boom", 700, 1100),
                choose("A minimum wage as a peace offering", "Hairdressers in Saxony will notice. So will hairdressers' employers.")
                    .pay(15, 0).does(&[Mood(Of::Labour, 9), People(Folk::Precarious, 7), Mood(Of::Business, -6), Unrest(-5)]).mark("deu_wage").then("boom", 700, 1100),
                choose("Retreat", "The reform will be renamed, delayed and then missed.")
                    .does(&[Unrest(-6), Votes(4), For(Income, -8, 1000), Mood(Of::Business, -6)]).then("boom", 700, 1000),
            ]),
        step("boom", "The World's Workshop", "factory",
            "Orders are up and foreign colleagues have stopped offering condolences and started complaining. They say Germany sells too much, buys too little and lectures too often. All three are being discussed at a summit, over German wine.",
            &[
                choose("Spend the surplus at home", "Bridges, schools and raises. The neighbours cheer, the Finance Ministry weeps.")
                    .pay(0, 25).does(&[With("FRA", 8), For(PublicMood, 3, 1100), Region("europe", 3)]),
                choose("Export even more", "It is not a policy. It is a temperament.")
                    .does(&[Plant(Good::Machinery, 1), Plant(Good::Vehicles, 1), With("FRA", -7), With("USA", -5)]),
                choose("Pay down the debt", "A balanced budget, framed, for the hallway.")
                    .does(&[Now(Administration, 1), Mood(Of::Business, 4), Now(Prestige, 1), For(Income, 4, 1500)]),
            ]).echo(&[(Did("deu_reform"), "Your own party still does not say thank you."), (Did("deu_wage"), "At least the hairdressers are smiling.")]),
    ]),
    chain("deu_valve", "The Valve in the Snow", Nation("DEU"), &[Over(G::Years, 1)], &[
        step("offer", "A Pipe Under the Sea", "drop",
            "Moscow offers a pipeline straight across the Baltic: cheap gas, no transit countries, no quarrels. Warsaw and Kyiv would like a word about the quarrels. The industry association has already ordered the ribbon.",
            &[
                choose("Build it", "Business is business. It says so in the brochure.")
                    .pay(10, 8).does(&[For(Income, 10, 2200), Now(EnergyCapacity, 5), With("RUS", 12), With("USA", -6), Land("POL", -6, 0), Land("UKR", -6, 0)]).mark("deu_pipe").then("cold", 800, 1400),
                choose("Only through the neighbours, with their consent", "Longer, dearer, and everyone keeps a hand on the tap.")
                    .pay(15, 6).does(&[Region("europe", 3), Land("UKR", 5, 2), With("RUS", -3), Now(EnergyCapacity, 2)]).then("cold", 800, 1300),
                choose("Buy ships' worth instead", "Terminals on the coast and gas from anyone with a tanker.")
                    .pay(10, 22).does(&[Now(EnergyCapacity, 4), With("USA", 6), With("RUS", -6)]).mark("deu_ships").then("cold", 800, 1300),
                choose("The old pipes will do", "They have done for thirty years. The ribbon is returned to the association.")
                    .does(&[Mood(Of::Business, -4), With("RUS", -3), Land("UKR", 3, 0)]).then("cold", 700, 1200),
            ]),
        step("cold", "Pressure Is Falling", "warning",
            "It is minus fourteen and the gauges at the border are dropping. The supplier says it is a technical matter. The technical matter began two days after a political one.",
            &[
                choose("Stand with the neighbours", "Share the reserves and accept the colder rooms.")
                    .does(&[Region("europe", 4), Now(Approval, -2), With("RUS", -8), For(Income, -8, 150)]).then("spring", 500, 900),
                choose("Call Moscow, make a private deal", "The flat stays warm. The hallway goes quiet when you enter.")
                    .odds(60, Abroad, &[(Did("deu_pipe"), 12, "the direct line gives them a reason to be nice"), (Likes("RUS", 25), 10, "relations are good")], &[Now(Approval, 2), With("RUS", 5), Region("europe", -4)], &[Now(EnergyCapacity, -5), Region("europe", -4), Now(Prestige, -4)]).then("spring", 500, 900),
                choose("Burn more coal", "The climate ministry has asked to be excluded from the minutes.")
                    .does(&[Mood(Of::Civic, -8), Now(EnergyCapacity, 3)]).then("spring", 500, 900),
            ]).echo(&[(Did("deu_ships"), "Two tankers are waiting off Wilhelmshaven, looking expensive and beautiful.")]),
        step("spring", "Never Again, Says the Committee", "lightning",
            "The snow is gone and so is the panic, which makes this the only week in which anything can be decided.",
            &[
                choose("No single supplier above a third", "A dull rule that would have been worth a fortune last winter.")
                    .pay(15, 15).does(&[Now(EnergyCapacity, 6), With("RUS", -5), Legit(3)]),
                choose("Insulate ten million homes", "The cheapest gas is the gas nobody burns.")
                    .pay(5, 25).does(&[Now(EnergyCapacity, 7), Mood(Of::Civic, 7), People(Folk::Workers, 3)]),
                choose("Trust that they need our money", "They do. That was also true last winter.")
                    .does(&[For(Income, 6, 1100), Now(Influence, 5)]),
            ]),
    ]).driven(&[(Dear(Good::Gas, 115), 12), (Likes("RUS", 15), 5)]),
    chain("deu_switch", "The Switch", Nation("DEU"), &[Over(G::Years, 2)], &[
        step("exit", "Nineteen Reactors and a Coalition", "atom",
            "Your coalition agreement promises an end to nuclear power and cheap electricity for industry. Both sentences are on the same page. The utilities have sent lawyers; the campaigners have sent a man dressed as a barrel.",
            &[
                choose("Set a closing date", "A date for every plant, then lights out and candles for the engineers.")
                    .does(&[Mood(Of::Civic, 9), Mood(Of::Business, -5), Now(EnergyCapacity, -4)]).mark("deu_exit").then("roofs", 800, 1200),
                choose("Keep them, and pay people to build wind", "The barrel man is disappointed. The wind is not.")
                    .pay(10, 20).does(&[Now(EnergyCapacity, 6), Mood(Of::Civic, -2)]).then("roofs", 800, 1200),
                choose("Run them as long as they are safe", "Safe is a technical word. You will be asked to spell it.")
                    .does(&[Mood(Of::Business, 5), Mood(Of::Civic, -8), Now(EnergyCapacity, 2)]).then("roofs", 700, 1100),
            ]),
        step("roofs", "A Million Roofs", "lightning",
            "Farmers have worked out that solar panels pay better than pigs. The guaranteed price is a triumph. The guaranteed bill lands on every household, along with a leaflet explaining why it is good news.",
            &[
                choose("Keep the guarantee", "Somebody has to buy the expensive ones first, so the world can buy the cheap ones.")
                    .pay(5, 15).does(&[Now(EnergyCapacity, 6), Science(60), Now(Approval, -2), Now(Prestige, 3)]).mark("deu_roofs").then("line", 800, 1200),
                choose("Cut it by half", "The pigs return.")
                    .does(&[Now(Approval, 2), Mood(Of::Farmers, -6), Mood(Of::Civic, -5)]).then("line", 800, 1200),
                choose("Exempt heavy industry from the levy", "The bakers have noticed who counts as heavy.")
                    .does(&[Mood(Of::Business, 7), People(Folk::Pensioners, -4), Plant(Good::Chemicals, 1)]).then("line", 800, 1200),
            ]),
        step("line", "Not in My Valley", "path",
            "The wind blows in the north and the factories stand in the south. In between lie seven hundred kilometres of people who are wholly in favour of clean energy and wholly against the cable.",
            &[
                choose("Bury the cable", "Eight times the price, and a blue ribbon from the hiking club.")
                    .pay(0, 30).does(&[Now(EnergyCapacity, 8), Legit(3)]),
                choose("Build pylons, fight the lawsuits", "Two hundred and eleven of them, at the last count.")
                    .pay(20, 10).odds(50, Desk, &[(Did("deu_roofs"), 8, "half the valley sells power itself")], &[Now(EnergyCapacity, 8), Now(Administration, 1)], &[Votes(-7), Now(Approval, -2)]),
                choose("Give the villages a share in the cable", "The fiercest opponent becomes treasurer.")
                    .only(VOTE).pay(5, 6).does(&[Now(EnergyCapacity, 7), Votes(5), Mood(Of::Farmers, 4)]),
                choose("Build it. The valley will be informed", "By loudspeaker, on a Sunday.")
                    .only(CLOSED).does(&[Now(EnergyCapacity, 8), Legit(-4), Unrest(4), Mood(Of::Farmers, -6)]),
                choose("Let the south buy from the neighbours", "France is delighted. France says so.")
                    .does(&[With("FRA", 6), Mood(Of::Business, -4), For(Income, -4, 900)]),
            ]).echo(&[(Did("deu_exit"), "The last reactors will not wait for the lawyers.")]),
    ]),
    chain("deu_cradle", "Empty Classrooms", Nation("DEU"), &[Over(G::Years, 8)], &[
        step("count", "The Statistician's Long Face", "people",
            "Every year for a generation the country has buried more people than it has welcomed. The statistician has brought a chart shaped like an urn, and apologises for the resemblance.",
            &[
                choose("A nursery place for every child", "So that nobody has to choose between a desk and a cradle.")
                    .pay(10, 25).does(&[People(Folk::Clerks, 6), Mood(Of::Civic, 6), Mood(Of::Faith, -4)]).mark("deu_nursery").then("border", 800, 1200),
                choose("Admit that this is a country of immigration", "Said aloud, in parliament, for the first time.")
                    .pay(20, 0).does(&[People(Folk::Minorities, 8), Mood(Of::Business, 7), Votes(-7)]).mark("deu_open").then("border", 700, 1100),
                choose("Work until sixty-seven", "Roofers have asked whether the minister has ever met a roofer.")
                    .does(&[For(Income, 9, 1800), Mood(Of::Labour, -8), People(Folk::Pensioners, -4)]).then("border", 800, 1200),
            ]),
        step("border", "Trains Full of Newcomers", "globe",
            "Abroad, a crisis has emptied whole towns, and a good part of them is standing on platform eleven. Volunteers have come with soup and far too many teddy bears. The state premiers have come with a list of questions.",
            &[
                choose("Let them in and organise", "Beds first, forms second, speeches last.")
                    .pay(10, 25).odds(55, Desk, &[(Did("deu_open"), 10, "offices and schools have practice"), (Did("deu_nursery"), 5, "there are places for the children")], &[Now(Prestige, 8), People(Folk::Minorities, 6), For(Income, 8, 2000)], &[Votes(-14), Unrest(7), Now(Prestige, 3)]).then("class", 700, 1100),
                choose("Share them out across Europe", "Eleven phone calls, nine excuses.")
                    .pay(15, 5).odds(40, Abroad, &[(Likes("FRA", 30), 10, "Paris is on your side")], &[Region("europe", 4), Legit(3)], &[Region("europe", -3), With("FRA", -3)]).then("class", 700, 1100),
                choose("Close the platform", "The teddy bears go to a museum.")
                    .does(&[Votes(5), Now(Prestige, -6), People(Folk::Minorities, -8), Mood(Of::Civic, -8)]).then("class", 700, 1100),
            ]),
        step("class", "Class 1b", "graduation",
            "In a primary school in Duisburg twenty-two children speak nine languages and argue in German about football. The headmistress would like two teachers, one caretaker and no more visits by politicians.",
            &[
                choose("Give her the teachers", "Hers and nine thousand like her.")
                    .pay(0, 20).does(&[Science(60), Legit(4), For(Income, 7, 2200)]),
                choose("Give her a medal", "It is cheaper and photographs well.")
                    .does(&[Now(Approval, 1), Mood(Of::Professionals, -4)]),
                choose("Let firms train them", "Apprenticeships from sixteen, in overalls.")
                    .pay(10, 5).odds(65, Desk, &[(Happy(Of::Business, 55), 8, "employers want to help")], &[Plant(Good::Machinery, 1), People(Folk::Minorities, 5)], &[Mood(Of::Business, -4)]),
            ]),
    ]),
];
