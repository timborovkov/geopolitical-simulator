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
        step("cracks", "Cracks in the Rails", "gear",
            "Engineers have found thousands of rails with dangerous cracks. The privatised network is divided between a track company and many train operators, and none of them accepts responsibility. The transport secretary asks for a decision.",
            &[
                choose("Slow every train until repaired", "Safety comes first, with months of delays for passengers.")
                    .does(&[Now(Approval, -3), Legit(2), For(Income, -6, 180)]).mark("gbr_rail_slow").then("bill", 200, 380),
                choose("Take the track into public hands", "Buy the network and bring responsibility under one owner.")
                    .pay(20, 25).does(&[Mood(Of::Labour, 8), Mood(Of::Business, -6), Votes(6)]).mark("gbr_rail_own").then("bill", 240, 420),
                choose("Fine the company", "Keep trains running and accept the risk of an accident.")
                    .odds(55, Desk, &[(Over(G::Administration, 90), 5, "inspectors know the worst sections")], &[Now(Approval, 1)], &[Now(Approval, -5), Legit(-5), Mood(Of::Labour, -5)])
                    .then("bill", 160, 300),
            ]),
        step("bill", "Crowded and Costly Trains", "clock",
            "Trains are full, late and expensive. The industry asks for new track and signals. The Treasury warns that the plan would cost far more than expected.",
            &[
                choose("Build a fast line to the north", "Start a large project that takes many years and meets local opposition.")
                    .pay(25, 40).does(&[For(Income, 8, 1800), Mood(Of::Business, 5), Votes(-4)]).mark("gbr_rail_fast").then("north", 700, 1100),
                choose("Repair the existing network", "Improve signals, drainage and junctions before building anything new.")
                    .pay(5, 15).does(&[Now(Administration, 1), For(PublicMood, 2, 900)]).then("north", 700, 1000),
                choose("Elect a passengers' board", "Give travellers a vote on how the railway is run.")
                    .only(VOTE).pay(10, 0).does(&[Votes(6), Legit(3), Now(EliteSupport, -3)]).then("north", 600, 900),
                choose("Appoint a state commissioner", "Give one official the power to enforce punctual service.")
                    .only(CLOSED).pay(5, 0).does(&[Loyal(3), Now(Administration, 1), Mood(Of::Labour, -4)]).then("north", 600, 900),
                choose("Raise fares", "Improve company finances at the expense of commuters.")
                    .does(&[Now(Cash, 8), People(Folk::Clerks, -4), Now(Approval, -2)]).then("north", 600, 900),
            ]).echo(&[
                (Did("gbr_rail_own"), "The track is now publicly owned, and passengers direct their complaints to the government."),
                (Did("gbr_rail_slow"), "There has been no fatal accident on the line since the year of speed limits."),
            ]),
        step("north", "The Purpose of the Railway", "path",
            "The cabinet is debating the long-term purpose of the railway. Northern cities ask for better connections with each other, while others want control over local services. Passengers mainly want reliable trains.",
            &[
                choose("Promise a northern network", "Connect the industrial cities of the north with new lines.")
                    .pay(15, 20).does(&[Votes(10), Mood(Of::Labour, 5), Plant(Good::Vehicles, 1)]),
                choose("Let cities run local trains", "Transfer services and responsibility to local councils.")
                    .does(&[Legit(3), Mood(Of::Civic, 5), Now(LegislativeSupport, -2)]),
                choose("Declare the reform complete", "Claim success and hope that services keep improving.")
                    .odds(45, Desk, &[(Did("gbr_rail_fast"), 20, "the fast line is ahead of schedule"), (Did("gbr_rail_own"), 5, "a single owner simplifies decisions")], &[Now(Approval, 3), Now(Prestige, 2)], &[Now(Approval, -3)]),
            ]),
    ]),
    chain("gbr_pound", "Britain and the Euro", Nation("GBR"), &[Peace], &[
        step("tests", "The Five Economic Tests", "coins",
            "Eleven European countries have adopted a common currency. The Treasury has set five economic tests for British membership, and the cabinet is divided. Business and newspapers press for a clear position.",
            &[
                choose("Prepare to join", "Begin technical preparations and campaign for membership.")
                    .pay(20, 5).does(&[With("DEU", 6), With("FRA", 6), Mood(Of::Business, 5), Votes(-8)]).mark("gbr_euro_in").then("vote", 400, 700),
                choose("Rule out membership", "Keep the pound, to the disappointment of business and European partners.")
                    .does(&[Votes(6), With("DEU", -4), With("FRA", -4), Mood(Of::Business, -4)]).mark("gbr_euro_out").then("club", 700, 1100),
                choose("Wait for the results", "Delay the decision until the Treasury has completed its study.")
                    .does(&[Now(LegislativeSupport, -1), Now(Influence, 5)]).then("club", 600, 1000),
            ]),
        step("vote", "The Euro Referendum", "megaphone",
            "A referendum on the euro has been called. Supporters stress trade and lower costs, while opponents stress sovereignty. The governing party itself is divided.",
            &[
                choose("Campaign on the economy", "Lead the campaign for membership in person.")
                    .pay(20, 3).odds(42, Circle, &[(Happy(Of::Business, 60), 8, "business funds the campaign"), (Over(G::Approval, 60), 6, "high public trust this year")],
                        &[For(Income, 14, 1800), With("DEU", 12), With("FRA", 12), Now(Prestige, 5)], &[Legit(-6), Votes(-15), Now(Prestige, -4)]).then("club", 700, 1000),
                choose("Stay out of the campaign", "Let others argue the case and limit the political damage.")
                    .odds(30, Luck, &[(Over(G::Approval, 60), 6, "high public trust this year")],
                        &[For(Income, 14, 1800), With("DEU", 10), With("FRA", 10)], &[Now(Prestige, -4), Votes(-5)]).then("club", 700, 1000),
                choose("Cancel the referendum", "Avoid defeat and lose credibility at home and abroad.")
                    .does(&[Legit(-4), Votes(-6), With("DEU", -5), With("FRA", -5)]).then("club", 700, 1000),
            ]),
        step("club", "A New European Treaty", "house",
            "European governments have agreed a new treaty with common rules for banks and borders. Britain is asked to sign. Many members of the governing party threaten to vote against it.",
            &[
                choose("Sign with exceptions", "Join the treaty and negotiate special terms for Britain.")
                    .pay(25, 0).odds(55, Abroad, &[(Did("gbr_euro_in"), 12, "Britain kept its word on the euro"), (Did("gbr_euro_out"), -6, "the earlier refusal is remembered")],
                        &[Now(Influence, 10), For(Income, 8, 1400), With("FRA", 5), With("DEU", 5)], &[Votes(-8), With("FRA", -4)]),
                choose("Refuse to sign", "Voters approve, while trade and European relations suffer.")
                    .does(&[Votes(10), With("FRA", -10), With("DEU", -10), For(Income, -6, 1000), Mood(Of::Faith, 4)]),
                choose("Leave it to Parliament", "Allow a long debate before any decision.")
                    .does(&[Now(LegislativeSupport, -4), Legit(1)]),
            ]),
    ]).driven(&[(Likes("DEU", 20), 5)]),
    chain("gbr_north_sea", "North Sea Oil", Nation("GBR"), &[Over(G::Course, 1)], &[
        step("peak", "Production Begins to Fall", "drop",
            "Oil and gas from the North Sea have supported British budgets for twenty-five years. Engineers report that production has reached its peak and will now decline. The Treasury asks how to use the remaining years.",
            &[
                choose("Raise taxes on oil companies", "Increase revenue now, although investment will fall.")
                    .does(&[For(Income, 14, 900), Mood(Of::Business, -6), Plant(Good::Oil, -1)]).mark("gbr_sea_taxed").then("rigs", 900, 1400),
                choose("Cut taxes for small fields", "Encourage companies to extract more of the remaining oil.")
                    .pay(5, 10).does(&[Plant(Good::Oil, 1), Mood(Of::Business, 5), Mood(Of::Civic, -3)]).mark("gbr_sea_drained").then("rigs", 900, 1400),
                choose("Start a savings fund", "Set part of the revenue aside for later years, as Norway does.")
                    .pay(15, 0).does(&[For(Income, -5, 700), Legit(3)]).mark("gbr_sea_fund").then("rigs", 1000, 1500),
            ]),
        step("rigs", "The Old Platforms", "anchor",
            "Hundreds of steel platforms must one day be removed, and nobody has set money aside for the work. Unions in Aberdeen ask what jobs will follow when the oil is gone.",
            &[
                choose("Build offshore wind farms", "Use the skills of the oil workers for renewable energy.")
                    .pay(15, 25).does(&[Now(EnergyCapacity, 6), Plant(Good::Steel, 1), Mood(Of::Labour, 6)]).then("winter", 700, 1100),
                choose("Make the companies pay", "Demand that the operators cover the full cost of removal.")
                    .odds(50, Desk, &[(Did("gbr_sea_taxed"), -10, "the companies already pay high taxes")], &[Now(Cash, 10), Mood(Of::Civic, 5)], &[Now(Cash, -8), Mood(Of::Business, -6)]).then("winter", 700, 1100),
                choose("Seek a cross-party agreement", "Agree an energy plan that will outlast the present government.")
                    .only(VOTE).pay(20, 0).does(&[Now(LegislativeSupport, 5), Now(EnergyCapacity, 5), Legit(3)]).then("winter", 600, 1000),
                choose("Set a deadline by decree", "Order the companies to finish the work quickly.")
                    .only(CLOSED).does(&[Now(EnergyCapacity, 3), Mood(Of::Business, -7), Loyal(2)]).then("winter", 600, 1000),
                choose("Leave the platforms in place", "Save money, against protest from environmental groups.")
                    .does(&[Mood(Of::Civic, -5), Now(Approval, -1)]).then("winter", 600, 1000),
            ]).echo(&[(Did("gbr_sea_fund"), "The savings fund could cover part of the cost.")]),
        step("winter", "Low Gas Reserves", "fire",
            "A long frost and a damaged pipeline have reduced British gas reserves to eleven days of supply. Prices are rising quickly. The government must decide who will receive gas first.",
            &[
                choose("Buy gas at any price", "Pay high prices for tankers that are already at sea.")
                    .pay(0, 15).does(&[Now(Approval, 2)]),
                choose("Ration gas for industry", "Keep homes warm while factories stop work.")
                    .does(&[Mood(Of::Business, -8), Mood(Of::Labour, -3), Now(Approval, 1), For(Income, -8, 120)]),
                choose("Sign a contract with Norway", "Secure long-term supplies from a reliable neighbour.")
                    .pay(15, 5).does(&[Now(EnergyCapacity, 5), Land("NOR", 5, 0)]),
            ]),
    ]).driven(&[(Dear(Good::Oil, 115), 10)]),
    chain("gbr_union", "The Future of the Union", Nation("GBR"), &[Over(G::Course, 4)], &[
        step("edinburgh", "Demands from Edinburgh", "flag",
            "The new Scottish Parliament was meant to settle the question of independence. Instead, its government asks for control over taxes and more public spending. Nationalists demand a referendum.",
            &[
                choose("Transfer tax powers", "Let Edinburgh raise more of the money that it spends.")
                    .pay(15, 0).does(&[Legit(4), Votes(-3), Mood(Of::Civic, 5), Mood(Of::CivilService, -4)]).mark("gbr_powers").then("street", 700, 1100),
                choose("Agree to a referendum", "Allow a single vote on independence with clear rules.")
                    .does(&[Now(Prestige, 2), Unrest(4)]).mark("gbr_vote").then("ballot", 400, 650),
                choose("Refuse further changes", "Defend the present arrangement and accept growing discontent.")
                    .does(&[Unrest(5), Votes(4), Legit(-2)]).then("street", 500, 800),
            ]),
        step("ballot", "The Independence Vote", "scroll",
            "Scotland will soon vote on independence. The gap between the two sides has narrowed in the final week. The main parties in London are discussing a late offer to undecided voters.",
            &[
                choose("Promise more self-government", "Offer wide powers over tax, transport and education.")
                    .pay(20, 5).odds(68, Home, &[(Happy(Of::Labour, 55), 5, "industrial towns are content")], &[Legit(8), Now(Prestige, 4)], &[Legit(-12), Now(Prestige, -12), Unrest(8)]).then("street", 700, 1000),
                choose("Warn of the economic risks", "Stress pensions, the pound and public finances.")
                    .odds(62, Circle, &[(Over(G::Approval, 58), 6, "voters still trust your word"), (Under(G::Approval, 45), -8, "voters want to punish the government")], &[Legit(4)], &[Legit(-12), Now(Prestige, -12), Unrest(8)]).then("street", 700, 1000),
                choose("Leave the decision to the Scots", "Avoid pressure and promise to respect the result.")
                    .odds(56, Luck, &[], &[Legit(6), Mood(Of::Civic, 6)], &[Legit(-9), Now(Prestige, -10)]).then("street", 700, 1000),
            ]),
        step("street", "Powers for Every Nation", "book",
            "Wales wants the same powers as Scotland, and the peace settlement in Northern Ireland needs a stable assembly. In England, people ask who speaks for them. Calls for a written constitution are growing.",
            &[
                choose("Draft a written constitution", "Set out the powers of each nation in one document.")
                    .pay(30, 2).odds(50, Home, &[(Did("gbr_powers"), 12, "earlier transfers of power worked")], &[Legit(8), Mood(Of::Civic, 8), For(InfluenceGain, 15, 1500)], &[Now(LegislativeSupport, -6), Legit(-3)]),
                choose("Give each nation a cabinet seat", "Include all four nations in the main decisions of government.")
                    .pay(10, 0).does(&[Legit(4), Now(Administration, -1), Unrest(-4)]),
                choose("Keep the present arrangement", "Continue with unwritten rules and gradual change.")
                    .does(&[Unrest(2), Now(Influence, 5)]),
            ]),
    ]),
    chain("gbr_ward", "The Health Service", Nation("GBR"), &[Over(G::Course, 9)], &[
        step("list", "Long Hospital Waits", "medic",
            "The health service is under pressure from an older population with more complex illnesses. Newspapers show patients waiting on trolleys in corridors. Doctors and nurses ask for more money and staff.",
            &[
                choose("Raise taxes for health care", "Promise that the extra revenue will go only to hospitals.")
                    .does(&[Votes(-4), Legit(4), For(PublicMood, 3, 1200), Mood(Of::Business, -3)]).mark("gbr_penny").then("winter", 500, 900),
                choose("Use private hospitals", "Reduce waiting lists quickly, against opposition from the unions.")
                    .pay(5, 15).does(&[Now(Approval, 2), Mood(Of::Labour, -7), Mood(Of::Business, 5)]).then("winter", 500, 900),
                choose("Set waiting time targets", "Require hospitals to treat emergency patients within four hours.")
                    .odds(45, Desk, &[], &[Now(Approval, 3), Now(Administration, 1)], &[Legit(-4), Mood(Of::Professionals, -6)]).then("winter", 500, 800),
            ]),
        step("winter", "Care for the Elderly", "heart",
            "Many patients are well enough to leave hospital but have nowhere to go. Care homes are closing, and relatives are giving up work. No party has yet presented a plan to pay for long-term care.",
            &[
                choose("Fund care for everyone", "The state covers the cost, at great expense to the budget.")
                    .pay(20, 35).does(&[People(Folk::Pensioners, 8), Votes(12), Legit(3)]),
                choose("Pay for care from estates", "Recover the cost after death, which opponents call a tax on dying.")
                    .odds(40, Home, &[(Did("gbr_penny"), 8, "the last health tax was well spent")], &[For(Income, 12, 1500), Legit(3)], &[Votes(-14), People(Folk::Pensioners, -6)]),
                choose("Appoint a commission", "Delay the decision until after the election.")
                    .does(&[Legit(-2), People(Folk::Pensioners, -3)]),
            ]),
    ]).driven(&[(Under(G::Approval, 50), 8)]),
    // ---- France ------------------------------------------------------------------
    chain("fra_hours", "The Thirty-Five-Hour Week", Nation("FRA"), &[], &[
        step("law", "Shorter Working Hours", "clock",
            "France is reducing the working week to thirty-five hours in the hope of creating jobs. Employers complain about higher costs. Workers in hospitals, transport and small shops ask whether the law applies to them.",
            &[
                choose("Apply it to everyone", "Guarantee the same right in all occupations.")
                    .pay(5, 15).does(&[Mood(Of::Labour, 8), Mood(Of::Business, -8), People(Folk::Workers, 5)]).mark("fra_hours_all").then("wards", 400, 700),
                choose("Allow exceptions for small firms", "Let employers and staff negotiate longer hours.")
                    .does(&[Mood(Of::Business, 5), Mood(Of::Labour, -5), For(Income, 5, 700)]).mark("fra_hours_soft").then("wards", 400, 700),
                choose("Abandon the reform", "Employers approve, and the unions prepare to strike.")
                    .pay(20, 0).odds(40, Home, &[(Happy(Of::Labour, 60), 8, "good relations with the unions")], &[For(Income, 12, 1400), Mood(Of::Business, 8)], &[Unrest(10), Mood(Of::Labour, -12), Now(Approval, -4)]).then("wards", 400, 700),
            ]),
        step("wards", "Overtime in the Hospitals", "medic",
            "Hospital staff have built up two million hours of unpaid leave because wards cannot replace them. Nurses are protesting outside the health ministry. The shorter working week has made the shortage worse.",
            &[
                choose("Hire more staff", "A lasting solution at a high cost.")
                    .pay(0, 25).does(&[Mood(Of::Professionals, 8), For(PublicMood, 2, 900)]).then("century", 700, 1100),
                choose("Pay for the unused leave", "Offer money in place of days off.")
                    .pay(5, 12).odds(60, Desk, &[(Did("fra_hours_soft"), 10, "the law already allows exceptions")], &[Now(Approval, 2)], &[Mood(Of::Professionals, -8), Unrest(4)]).then("century", 700, 1000),
                choose("Negotiate with the unions", "Seek an agreement in direct talks at the ministry.")
                    .only(VOTE).pay(15, 0).odds(55, Circle, &[], &[Mood(Of::Labour, 8), Votes(6)], &[Unrest(5), Votes(-4)]).then("century", 600, 900),
                choose("Order doctors to work", "Use emergency powers to keep hospitals open.")
                    .only(CLOSED).does(&[Mood(Of::Professionals, -9), Legit(-3), Loyal(3)]).then("century", 600, 900),
                choose("Praise their dedication", "Offer recognition without any new measures.")
                    .does(&[Mood(Of::Professionals, -9), Unrest(3)]).then("century", 600, 900),
            ]),
        step("century", "The Debate on Working Time", "scales",
            "Ten years later, economists still disagree about the shorter working week. French workers are very productive, but unemployment remains high. Employers and unions both ask for a clear decision.",
            &[
                choose("Negotiate by industry", "Allow longer hours in return for better pay.")
                    .pay(20, 0).odds(55, Home, &[(Did("fra_hours_all"), -5, "workers defend their free time")], &[For(Income, 12, 1600), Mood(Of::Labour, 4), Mood(Of::Business, 5)], &[Mood(Of::Labour, -6), Unrest(4)]),
                choose("Keep the thirty-five-hour week", "Defend a social right, against criticism from employers.")
                    .does(&[Mood(Of::Labour, 8), Now(Prestige, 2), Mood(Of::Business, -6)]),
                choose("Cut taxes on low wages", "Make it cheaper to hire workers, at a cost to the budget.")
                    .pay(0, 20).does(&[For(Income, 9, 1500), People(Folk::Precarious, 5)]),
            ]),
    ]),
    chain("fra_ring_road", "The Suburban Estates", Nation("FRA"), &[Over(G::Course, 2)], &[
        step("towers", "Neglected Housing Estates", "buildings",
            "Large housing estates were built around French cities for workers in factories that have since closed. Unemployment is high, and many buildings are in poor condition. Mayors ask for investment, while the interior minister calls for more police.",
            &[
                choose("Replace towers with new housing", "Demolish the worst blocks and build smaller homes and streets.")
                    .pay(15, 35).does(&[People(Folk::Precarious, 6), People(Folk::Minorities, 6)]).mark("fra_streets").then("night", 700, 1100),
                choose("Introduce community policing", "Assign officers who know the residents and work with local clubs.")
                    .pay(5, 10).does(&[Legit(3), Mood(Of::Security, -4), People(Folk::Minorities, 4)]).mark("fra_names").then("night", 600, 1000),
                choose("Increase police patrols", "Show a strong presence, at the cost of trust among residents.")
                    .does(&[Mood(Of::Security, 6), Votes(5), People(Folk::Minorities, -7)]).then("night", 500, 800),
            ]),
        step("night", "Unrest in the Suburbs", "fire",
            "A teenager has been seriously injured in a collision with a police car. Accounts of the accident differ. Cars have been set on fire in eleven towns, and the unrest is spreading.",
            &[
                choose("Visit the town tonight", "Speak with the family and residents in person.")
                    .odds(55, Home, &[(Did("fra_streets"), 12, "earlier investment in new housing"), (Did("fra_names"), 15, "local officers are trusted")], &[Legit(6), Unrest(-6), Now(Approval, 3)], &[Unrest(5), Now(Approval, -3)]).then("school", 700, 1100),
                choose("Open an independent inquiry", "Establish the facts, although the police object.")
                    .pay(10, 0).does(&[Legit(4), Mood(Of::Security, -7), Unrest(-3)]).then("school", 700, 1100),
                choose("Declare a state of emergency", "Impose curfews to restore order quickly.")
                    .does(&[Unrest(-5), Mood(Of::Security, 6), People(Folk::Minorities, -9), Legit(-3), With("all", -1)]).then("school", 700, 1100),
            ]),
        step("school", "Discrimination in Employment", "graduation",
            "A study has shown that job applicants from poor suburbs receive far fewer replies than others with the same qualifications. The state does not record ethnic origin and has no official figures. Campaigners ask for new laws.",
            &[
                choose("Require anonymous applications", "Remove names and addresses from the first stage of recruitment.")
                    .pay(15, 0).does(&[People(Folk::Minorities, 7), Mood(Of::Business, -4), Legit(3)]),
                choose("Open elite schools to the estates", "Reserve places for the best pupils from every district.")
                    .pay(5, 8).odds(60, Desk, &[(Did("fra_streets"), 8, "families now stay in the area")], &[Science(40), People(Folk::Minorities, 6), Now(Prestige, 2)], &[Mood(Of::Professionals, -7)]),
                choose("Hold a national debate", "Invite citizens in every town to submit proposals.")
                    .only(VOTE).pay(10, 2).does(&[Votes(7), Mood(Of::Civic, 5), Legit(2)]),
                choose("Assign school places by decree", "Mix pupils from different districts, against the wishes of the elite.")
                    .only(CLOSED).does(&[People(Folk::Minorities, 6), Now(EliteSupport, -5), Loyal(-2)]),
                choose("Rely on existing law", "Insist that the law already treats everyone equally.")
                    .does(&[People(Folk::Minorities, -5), Votes(3)]),
            ]),
    ]).driven(&[(Over(G::Unrest, 25), 10)]),
    chain("fra_reactors", "Nuclear Power", Nation("FRA"), &[Over(G::Course, 1)], &[
        step("ageing", "Ageing Reactors", "atom",
            "Nuclear reactors supply about three quarters of French electricity. Most were built within a few years and will reach the end of their life at the same time. The state utility asks for a long-term plan.",
            &[
                choose("Order new reactors", "Build a larger and safer design, with the risks of a first model.")
                    .pay(20, 40).does(&[Plant(Good::Machinery, 1), Now(Prestige, 3)]).mark("fra_new_reactor").then("concrete", 900, 1400),
                choose("Extend the old reactors", "Replace major parts and run them for another twenty years.")
                    .pay(5, 18).does(&[Now(EnergyCapacity, 4), Mood(Of::Civic, -5)]).mark("fra_old_reactors").then("concrete", 900, 1300),
                choose("Expand wind and solar power", "Replace reactors gradually, against objections from local communities.")
                    .pay(15, 22).does(&[Mood(Of::Civic, 8), Mood(Of::Labour, -4), Now(EnergyCapacity, 3)]).mark("fra_green").then("concrete", 900, 1300),
                choose("Postpone the decision", "Avoid the costs now and leave the problem to the next government.")
                    .does(&[Now(LegislativeSupport, 1), Now(EnergyCapacity, -3)]).then("concrete", 800, 1200),
            ]),
        step("concrete", "A Faulty Pipe", "gear",
            "An inspector has found a possible fault in a cooling pipe. A third of all reactors use the same part. A full inspection would mean shutting down many plants in winter.",
            &[
                choose("Shut down all affected reactors", "Safety comes first, with a risk of power shortages.")
                    .does(&[Legit(5), Now(EnergyCapacity, -4), Now(Approval, -3), Mood(Of::Civic, 6)]).then("export", 700, 1100),
                choose("Inspect them one by one", "Keep most plants running during the inspection.")
                    .odds(72, Desk, &[(Did("fra_old_reactors"), -8, "the oldest reactors show more wear")], &[Now(Administration, 1)], &[Now(EnergyCapacity, -9), Legit(-7), Now(Approval, -4)]).then("export", 700, 1100),
                choose("Suppress the report", "The inspector has kept a copy, and the truth may come out.")
                    .odds(35, Luck, &[], &[Now(Influence, 5)], &[Legit(-10), Mood(Of::Civic, -10), Mood(Of::Professionals, -6)]).then("export", 700, 1100),
            ]),
        step("export", "Reactors for Export", "handshake",
            "Several foreign governments want to buy French reactors. The industry hopes for large contracts, while diplomats warn that some buyers may seek nuclear weapons. The government must set the terms.",
            &[
                choose("Sell under strict inspection", "Offer reactors to states that accept international controls.")
                    .odds(58, Abroad, &[(Did("fra_new_reactor"), 12, "the new model works well"), (Did("fra_green"), -8, "buyers question the move to renewables")], &[For(Income, 16, 1600), Now(Prestige, 5), Region("middle_east", 3)], &[Now(Cash, -12), Now(Prestige, -3)]),
                choose("Export electricity to neighbours", "Build power lines in Europe instead of reactors abroad.")
                    .does(&[Region("europe", 4), For(Income, 6, 1400), With("DEU", 4)]),
                choose("Keep the technology at home", "Concentrate on a secure supply for France.")
                    .does(&[Now(EnergyCapacity, 3), Mood(Of::Civic, 3)]),
            ]),
    ]),
    chain("fra_africa", "France in Africa", Nation("FRA"), &[Peace], &[
        step("palace", "An Ally Asks for Troops", "globe",
            "A long-serving West African president reports fighting near the capital and asks for French soldiers. He has been a close partner for decades, but his rule is unpopular. French citizens in the country are at risk.",
            &[
                choose("Send troops to defend him", "Protect an old ally, as France has often done before.")
                    .odds(65, Force, &[], &[Region("africa", 5), Now(Influence, 10)], &[Region("africa", -5), Now(Prestige, -6), Legit(-4)]).mark("fra_paras").then("base", 700, 1100),
                choose("Protect civilians only", "Evacuate French citizens and guard the hospital without taking sides.")
                    .pay(10, 5).does(&[Now(Prestige, 3), With("all", 1), Land("CIV", 3, 6)]).then("base", 700, 1100),
                choose("Decline to intervene", "Break with past practice, to the dismay of allies and generals.")
                    .does(&[Region("africa", -3), Legit(2), Mood(Of::Civic, 4), Mood(Of::Security, -4)]).mark("fra_silence").then("base", 700, 1100),
            ]),
        step("base", "The African Bases", "shield",
            "A defence review asks whether France should keep its military bases in Africa. The generals value the influence that they provide. Many young Africans see them as a remnant of colonial rule.",
            &[
                choose("Close the bases", "Train African peacekeepers in their place.")
                    .pay(15, 8).does(&[Region("africa", 5), With("ZAF", 8), Mood(Of::Security, -7), Now(Readiness, -2)]).then("coin", 800, 1200),
                choose("Keep one base under a public treaty", "End secret agreements and make the terms open to all.")
                    .pay(10, 0).does(&[Legit(4), Region("africa", 2)]).then("coin", 800, 1200),
                choose("Keep all the bases", "Maintain military influence despite growing criticism.")
                    .odds(45, Abroad, &[(Did("fra_paras"), -10, "the last intervention is remembered")], &[Region("africa", 6), Now(Readiness, 3)], &[Region("africa", -7), Now(Prestige, -4)]).then("coin", 800, 1200),
            ]),
        step("coin", "The CFA Franc", "coins",
            "Fourteen African countries use a currency whose value is guaranteed by France. Their governments appreciate its stability, while critics see it as a sign of dependence. A delegation has arrived with proposals for reform.",
            &[
                choose("Help them create their own currency", "Support a new central bank without a French seat on its board.")
                    .pay(20, 6).does(&[Region("africa", 7), Now(Prestige, 4), With("all", 1)]),
                choose("Keep the guarantee and the seat", "Maintain stability together with French influence.")
                    .does(&[For(Income, 5, 1200), Region("africa", -3)]),
                choose("End the arrangement at once", "Save money and leave African markets in uncertainty.")
                    .does(&[Region("africa", -5), Now(Cash, 6), Land("SEN", -4, -6)]),
            ]).echo(&[(Did("fra_silence"), "African leaders recall that France refused to intervene in the crisis.")]),
    ]),
    chain("fra_sixty", "Pension Reform", Nation("FRA"), &[Over(G::Course, 8)], &[
        step("sum", "The Cost of Pensions", "hourglass",
            "In 1960 there were four workers for every pensioner. Soon there will be fewer than two. The budget minister warns that the present retirement age of sixty cannot be maintained without higher contributions.",
            &[
                choose("Raise the retirement age", "Increase it by four months each year, against union resistance.")
                    .pay(20, 0).does(&[Mood(Of::Labour, -10), Unrest(6), For(Income, 14, 2000)]).mark("fra_age").then("strike", 60, 140),
                choose("Raise contributions", "Workers and employers pay more, especially the young.")
                    .does(&[Mood(Of::Business, -6), For(Income, 7, 1500), People(Folk::Students, -4)]).then("strike", 500, 800),
                choose("Commission another study", "Postpone the reform while the deficit grows.")
                    .does(&[Legit(-2), For(Income, -5, 1500)]).then("strike", 600, 900),
            ]),
        step("strike", "A General Strike", "fist",
            "Strikes against the pension plans have stopped trains, schools and refuse collection. Polls show support for both the reform and the strikers. The unions demand its withdrawal.",
            &[
                choose("Stand by the reform", "Wait until support for the strike declines.")
                    .odds(45, Circle, &[(Did("fra_age"), -5, "the reform affects everyone"), (Happy(Of::Labour, 50), 10, "the unions are divided")], &[For(Income, 10, 1800), Legit(3), Now(Prestige, 2)], &[Now(Approval, -6), Unrest(10), Legit(-5)]),
                choose("Exempt people who started young", "Allow workers with long careers to retire earlier.")
                    .pay(15, 10).does(&[Mood(Of::Labour, 7), Unrest(-6), Legit(3)]),
                choose("Withdraw the reform", "End the strike at the cost of authority and savings.")
                    .does(&[Now(Approval, 2), Unrest(-8), Legit(-4), Mood(Of::Business, -6)]),
            ]),
    ]).driven(&[(Over(G::Debt, 60), 8)]),
    // ---- Germany -----------------------------------------------------------------
    chain("deu_east", "Eastern Germany", Nation("DEU"), &[], &[
        step("letter", "Ten Years after Reunification", "house",
            "Ten years after reunification, eastern Germany has new roads and renovated towns, but too few jobs. Young people are moving west. Mayors ask whether financial support will continue.",
            &[
                choose("Extend support for ten years", "Continue transfers from west to east.")
                    .pay(5, 25).does(&[People(Folk::Workers, 5), Legit(4), Votes(4)]).mark("deu_solid").then("works", 600, 1000),
                choose("Focus on six cities", "Invest in universities and industry, leaving smaller towns behind.")
                    .pay(15, 15).does(&[Science(40), Plant(Good::Electronics, 1), People(Folk::Precarious, -4)]).mark("deu_lights").then("works", 600, 1000),
                choose("End special support", "Save money and expect the east to manage alone.")
                    .does(&[For(Income, 6, 900), Unrest(4), People(Folk::Precarious, -6)]).then("works", 500, 900),
            ]),
        step("works", "A Chip Factory for Saxony", "cpu",
            "A foreign company is considering a chip factory in the east with three thousand jobs. It asks for a large subsidy that may conflict with European competition rules. Other countries have made offers as well.",
            &[
                choose("Pay the subsidy", "Secure the jobs and justify the cost in public.")
                    .pay(5, 20).odds(65, Desk, &[(Did("deu_lights"), 15, "a strong local university")], &[Plant(Good::Electronics, 2), Now(Approval, 2)], &[Now(Approval, -3), Mood(Of::Business, -4)]).then("ballot", 800, 1200),
                choose("Offer training instead", "Provide skilled workers rather than cash.")
                    .pay(0, 5).odds(45, Desk, &[(Did("deu_lights"), 12, "a strong local university")], &[Plant(Good::Electronics, 2)], &[People(Folk::Workers, -3)]).then("ballot", 800, 1200),
                choose("Follow the European rules", "The company will probably build its factory elsewhere.")
                    .does(&[With("FRA", 3), People(Folk::Precarious, -4)]).then("ballot", 700, 1100),
            ]),
        step("ballot", "Discontent in the East", "megaphone",
            "Protest parties are gaining support in the east. Researchers say that many residents feel ignored, because most senior posts in business, courts and media are held by people from the west.",
            &[
                choose("Move ministries to the east", "Transfer offices and jobs, although civil servants object.")
                    .pay(20, 10).does(&[Legit(5), Mood(Of::CivilService, -7), People(Folk::Precarious, 6)]),
                choose("Hold forty public meetings", "Listen to residents in their own towns.")
                    .pay(5, 1).odds(58, Home, &[(Did("deu_solid"), 10, "financial support continued")], &[Votes(8), Legit(4), Unrest(-4)], &[Votes(-5), Now(Approval, -2)]),
                choose("Call for patience", "Admit that equal living standards will take much longer than promised.")
                    .does(&[Votes(-6), Unrest(4)]),
            ]),
    ]),
    chain("deu_queue", "Mass Unemployment", Nation("DEU"), &[Under(G::Course, 14)], &[
        step("office", "The Employment Office", "people",
            "Close to four million people are out of work. An audit has shown that the federal employment office exaggerated its success in finding jobs. Calls for a fundamental reform are growing.",
            &[
                choose("Reform the welfare system", "Cut benefits and loosen labour rules, against fierce union opposition.")
                    .pay(25, 0).does(&[Mood(Of::Labour, -12), Mood(Of::Business, 9), Votes(-12), For(Income, 12, 2200)]).mark("deu_reform").then("monday", 200, 400),
                choose("Agree a pact for jobs", "Bring unions and employers together to share the burden.")
                    .pay(20, 5).odds(48, Home, &[(Happy(Of::Labour, 55), 8, "the unions trust you"), (Happy(Of::Business, 55), 8, "employers trust you")], &[For(Income, 10, 1800), Legit(4)], &[Legit(-2), Mood(Of::Business, -4)]).then("monday", 500, 800),
                choose("Form a cross-party commission", "Share responsibility for reform with the opposition.")
                    .only(VOTE).pay(15, 0).does(&[Now(LegislativeSupport, 5), For(Income, 6, 1200), Votes(-2)]).then("monday", 500, 800),
                choose("Assign work to everyone", "End unemployment by decree, at a cost to productivity.")
                    .only(CLOSED).pay(0, 12).does(&[People(Folk::Precarious, 5), For(Income, -8, 1200), Loyal(4)]).then("monday", 500, 800),
                choose("Replace the head of the office", "Change the leadership without changing the system.")
                    .does(&[Now(Approval, 1), For(Income, -4, 900)]).then("monday", 500, 800),
            ]),
        step("monday", "Protests against the Reform", "fist",
            "Tens of thousands of people are marching every Monday against cuts to benefits. The organisers compare the marches with those that helped to end communist rule in 1989. Your own party is becoming nervous.",
            &[
                choose("Continue with the reform", "Defend the plan and wait for results.")
                    .odds(50, Circle, &[(Did("deu_reform"), 6, "the first new jobs have appeared")], &[Legit(4), For(Income, 8, 1500)], &[Votes(-10), Unrest(8)]).then("boom", 700, 1100),
                choose("Introduce a minimum wage", "Help low earners, although employers object.")
                    .pay(15, 0).does(&[Mood(Of::Labour, 9), People(Folk::Precarious, 7), Mood(Of::Business, -6), Unrest(-5)]).mark("deu_wage").then("boom", 700, 1100),
                choose("Withdraw the reform", "End the protests and accept slower growth.")
                    .does(&[Unrest(-6), Votes(4), For(Income, -8, 1000), Mood(Of::Business, -6)]).then("boom", 700, 1000),
            ]),
        step("boom", "The Export Surplus", "factory",
            "German industry is selling more abroad than ever before. European partners complain that Germany exports too much and buys too little from them. The matter is on the agenda of the next summit.",
            &[
                choose("Invest the surplus at home", "Spend more on roads, schools and wages, as partners request.")
                    .pay(0, 25).does(&[With("FRA", 8), For(PublicMood, 3, 1100), Region("europe", 3)]),
                choose("Support exports further", "Strengthen industry at the expense of relations with partners.")
                    .does(&[Plant(Good::Machinery, 1), Plant(Good::Vehicles, 1), With("FRA", -7), With("USA", -5)]),
                choose("Reduce the national debt", "Balance the budget and avoid new commitments.")
                    .does(&[Now(Administration, 1), Mood(Of::Business, 4), Now(Prestige, 1), For(Income, 4, 1500)]),
            ]).echo(&[(Did("deu_reform"), "Many members of your own party still oppose the welfare reform."), (Did("deu_wage"), "Low-paid workers have benefited from the minimum wage.")]),
    ]),
    chain("deu_valve", "Gas from Russia", Nation("DEU"), &[Over(G::Course, 1)], &[
        step("offer", "A Pipeline under the Baltic", "drop",
            "Moscow proposes a direct gas pipeline to Germany through the Baltic Sea. It would provide cheap energy without transit countries. Poland and Ukraine warn that it would weaken their position.",
            &[
                choose("Build the pipeline", "Secure cheap gas and accept criticism from allies.")
                    .pay(10, 8).does(&[For(Income, 10, 2200), Now(EnergyCapacity, 5), With("RUS", 12), With("USA", -6), Land("POL", -6, 0), Land("UKR", -6, 0)]).mark("deu_pipe").then("cold", 800, 1400),
                choose("Agree a route with the neighbours", "Pay more for a pipeline that includes Poland and Ukraine.")
                    .pay(15, 6).does(&[Region("europe", 3), Land("UKR", 5, 2), With("RUS", -3), Now(EnergyCapacity, 2)]).then("cold", 800, 1300),
                choose("Import gas by ship", "Build coastal terminals and buy from several suppliers.")
                    .pay(10, 22).does(&[Now(EnergyCapacity, 4), With("USA", 6), With("RUS", -6)]).mark("deu_ships").then("cold", 800, 1300),
                choose("Keep the existing pipelines", "Decline the project, to the disappointment of industry.")
                    .does(&[Mood(Of::Business, -4), With("RUS", -3), Land("UKR", 3, 0)]).then("cold", 700, 1200),
            ]),
        step("cold", "Falling Gas Pressure", "warning",
            "During a severe frost, gas supplies from the east have fallen sharply. The supplier speaks of a technical problem, but it follows a political dispute. Several European countries are already short of gas.",
            &[
                choose("Share reserves with neighbours", "Show solidarity and accept lower temperatures at home.")
                    .does(&[Region("europe", 4), Now(Approval, -2), With("RUS", -8), For(Income, -8, 150)]).then("spring", 500, 900),
                choose("Make a private deal with Moscow", "Secure German supplies at the expense of trust in Europe.")
                    .odds(60, Abroad, &[(Did("deu_pipe"), 12, "the direct pipeline gives you influence"), (Likes("RUS", 25), 10, "good relations with Moscow")], &[Now(Approval, 2), With("RUS", 5), Region("europe", -4)], &[Now(EnergyCapacity, -5), Region("europe", -4), Now(Prestige, -4)]).then("spring", 500, 900),
                choose("Burn more coal", "Replace gas with coal, against protest from environmental groups.")
                    .does(&[Mood(Of::Civic, -8), Now(EnergyCapacity, 3)]).then("spring", 500, 900),
            ]).echo(&[(Did("deu_ships"), "Two gas tankers are waiting off the coast at Wilhelmshaven.")]),
        step("spring", "Lessons from the Gas Crisis", "lightning",
            "Gas supplies have returned to normal. A parliamentary committee recommends lasting measures to prevent another shortage. Interest in the subject will fade quickly.",
            &[
                choose("Limit each supplier to one third", "Require energy companies to buy from several countries.")
                    .pay(15, 15).does(&[Now(EnergyCapacity, 6), With("RUS", -5), Legit(3)]),
                choose("Insulate ten million homes", "Reduce demand with grants for renovation.")
                    .pay(5, 25).does(&[Now(EnergyCapacity, 7), Mood(Of::Civic, 7), People(Folk::Workers, 3)]),
                choose("Trust the existing contracts", "Avoid extra costs and rely on the supplier's need for income.")
                    .does(&[For(Income, 6, 1100), Now(Influence, 5)]),
            ]),
    ]).driven(&[(Dear(Good::Gas, 115), 12), (Likes("RUS", 15), 5)]),
    chain("deu_switch", "The Energy Transition", Nation("DEU"), &[Over(G::Course, 2)], &[
        step("exit", "The Nuclear Question", "atom",
            "The coalition agreement promises an end to nuclear power and also cheap electricity for industry. Germany has nineteen reactors. Energy companies threaten legal action, while campaigners demand rapid closure.",
            &[
                choose("Set a date for closure", "Close the reactors step by step and replace their output.")
                    .does(&[Mood(Of::Civic, 9), Mood(Of::Business, -5), Now(EnergyCapacity, -4)]).mark("deu_exit").then("roofs", 800, 1200),
                choose("Keep them and add wind power", "Use income from existing reactors to expand renewable energy.")
                    .pay(10, 20).does(&[Now(EnergyCapacity, 6), Mood(Of::Civic, -2)]).then("roofs", 800, 1200),
                choose("Run them as long as they are safe", "Protect industry from high prices, against the wishes of campaigners.")
                    .does(&[Mood(Of::Business, 5), Mood(Of::Civic, -8), Now(EnergyCapacity, 2)]).then("roofs", 700, 1100),
            ]),
        step("roofs", "The Cost of Solar Power", "lightning",
            "Guaranteed prices have led farmers and homeowners to install solar panels in large numbers. The cost is added to every household's electricity bill. Consumers and industry ask for relief.",
            &[
                choose("Keep the guaranteed price", "Support a young technology until it becomes cheaper.")
                    .pay(5, 15).does(&[Now(EnergyCapacity, 6), Science(60), Now(Approval, -2), Now(Prestige, 3)]).mark("deu_roofs").then("line", 800, 1200),
                choose("Cut the guarantee by half", "Lower bills for consumers, while fewer panels are built.")
                    .does(&[Now(Approval, 2), Mood(Of::Farmers, -6), Mood(Of::Civic, -5)]).then("line", 800, 1200),
                choose("Exempt heavy industry", "Protect factories and leave households to pay more.")
                    .does(&[Mood(Of::Business, 7), People(Folk::Pensioners, -4), Plant(Good::Chemicals, 1)]).then("line", 800, 1200),
            ]),
        step("line", "Power Lines to the South", "path",
            "Most wind power is generated in the north, while many factories are in the south. New power lines are needed, but residents along the route object. The project is years behind schedule.",
            &[
                choose("Lay underground cables", "Avoid most protests at a much higher cost.")
                    .pay(0, 30).does(&[Now(EnergyCapacity, 8), Legit(3)]),
                choose("Build overhead lines", "Accept lawsuits from local residents.")
                    .pay(20, 10).odds(50, Desk, &[(Did("deu_roofs"), 8, "local people sell their own power")], &[Now(EnergyCapacity, 8), Now(Administration, 1)], &[Votes(-7), Now(Approval, -2)]),
                choose("Give villages a share", "Let communities along the route earn money from the line.")
                    .only(VOTE).pay(5, 6).does(&[Now(EnergyCapacity, 7), Votes(5), Mood(Of::Farmers, 4)]),
                choose("Build without consultation", "Finish quickly, at the cost of legitimacy in the countryside.")
                    .only(CLOSED).does(&[Now(EnergyCapacity, 8), Legit(-4), Unrest(4), Mood(Of::Farmers, -6)]),
                choose("Import power for the south", "Buy electricity from France instead of building new lines.")
                    .does(&[With("FRA", 6), Mood(Of::Business, -4), For(Income, -4, 900)]),
            ]).echo(&[(Did("deu_exit"), "The closure date for the last reactors is approaching.")]),
    ]),
    chain("deu_cradle", "An Ageing Germany", Nation("DEU"), &[Over(G::Course, 8)], &[
        step("count", "Too Few Children", "people",
            "For almost thirty years, more people have died in Germany than have been born. Statisticians warn of a shortage of workers and rising pension costs. The government is asked for a long-term answer.",
            &[
                choose("A nursery place for every child", "Help parents to combine work and family.")
                    .pay(10, 25).does(&[People(Folk::Clerks, 6), Mood(Of::Civic, 6), Mood(Of::Faith, -4)]).mark("deu_nursery").then("border", 800, 1200),
                choose("Open the country to immigration", "Accept officially that Germany needs workers from abroad.")
                    .pay(20, 0).does(&[People(Folk::Minorities, 8), Mood(Of::Business, 7), Votes(-7)]).mark("deu_open").then("border", 700, 1100),
                choose("Raise the pension age", "Extend working life to sixty-seven, against union opposition.")
                    .does(&[For(Income, 9, 1800), Mood(Of::Labour, -8), People(Folk::Pensioners, -4)]).then("border", 800, 1200),
            ]),
        step("border", "Refugees at the Border", "globe",
            "A crisis abroad has forced large numbers of people to flee, and thousands are arriving by train. Volunteers provide food and clothing. State governments ask how many people they will have to house.",
            &[
                choose("Admit and house them", "Organise shelter first and formal procedures afterwards.")
                    .pay(10, 25).odds(55, Desk, &[(Did("deu_open"), 10, "experience with immigration"), (Did("deu_nursery"), 5, "enough nursery places")], &[Now(Prestige, 8), People(Folk::Minorities, 6), For(Income, 8, 2000)], &[Votes(-14), Unrest(7), Now(Prestige, 3)]).then("class", 700, 1100),
                choose("Seek a European agreement", "Ask other countries to accept a fair share.")
                    .pay(15, 5).odds(40, Abroad, &[(Likes("FRA", 30), 10, "support from Paris")], &[Region("europe", 4), Legit(3)], &[Region("europe", -3), With("FRA", -3)]).then("class", 700, 1100),
                choose("Close the border", "Voters approve, while churches and civic groups protest.")
                    .does(&[Votes(5), Now(Prestige, -6), People(Folk::Minorities, -8), Mood(Of::Civic, -8)]).then("class", 700, 1100),
            ]),
        step("class", "Schools in Diverse Districts", "graduation",
            "In a primary school in Duisburg, twenty-two children speak nine different languages at home. Most learn German quickly, but teachers are overworked. The head teacher asks for more staff.",
            &[
                choose("Hire more teachers", "Fund additional posts at thousands of schools.")
                    .pay(0, 20).does(&[Science(60), Legit(4), For(Income, 7, 2200)]),
                choose("Honour the head teacher", "Offer public recognition without additional staff.")
                    .does(&[Now(Approval, 1), Mood(Of::Professionals, -4)]),
                choose("Let companies train them", "Offer apprenticeships from the age of sixteen.")
                    .pay(10, 5).odds(65, Desk, &[(Happy(Of::Business, 55), 8, "employers want to help")], &[Plant(Good::Machinery, 1), People(Folk::Minorities, 5)], &[Mood(Of::Business, -4)]),
            ]),
    ]),
];
