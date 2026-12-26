//! Finland.
//!
//! Background around 1 January 2000: a presidential vote sixteen days away and a new
//! constitution two months away; a boom carried by telephones after the slump of the
//! nineties; one worker in ten without a job; young people leaving the north; talk of a
//! fifth reactor; no alliance and a long border with Russia. The rest is fiction.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("fin_winter", "The Presidential Election", Nation("FIN"), &[], &[
        step("doors", "The Winter Campaign", "envelope",
            "Finland elects a president in the middle of winter. Campaign teams are visiting homes across the country, and many citizens have already voted by post. Your party asks which theme it should put at the centre of its campaign.",
            &[
                choose("Campaign on peace and diplomacy", "Stress mediation and small-state cooperation, although the military finds the message too soft.")
                    .pay(8, 0).does(&[Now(Prestige, 4), Mood(Of::Civic, 6), Mood(Of::Security, -4)]).mark("fin_dove").then("coat", 45, 90),
                choose("Campaign on rural decline", "Promise help for villages that are losing people, at the risk of boring business voters.")
                    .pay(5, 0).does(&[Mood(Of::Farmers, 7), People(Folk::Farmers, 5), Mood(Of::Business, -4)]).mark("fin_village").then("coat", 45, 90),
                choose("Run a cautious campaign", "Avoid firm promises and rely on general goodwill.")
                    .does(&[Now(Approval, 2), Mood(Of::Civic, -2)]).then("coat", 45, 90),
            ]),
        step("coat", "The New Constitution", "scroll",
            "The new constitution takes effect on 1 March and moves power from the president to the cabinet. Lawyers disagree on how much foreign policy the president keeps. Both leaders now plan to travel to the same European summit.",
            &[
                choose("Let the cabinet lead", "The prime minister represents Finland alone, which is clearer but less popular.")
                    .pay(10, 0).does(&[Now(Administration, 3), Legit(4), Now(Approval, -3)]).mark("fin_front").then("chair", 700, 1100),
                choose("Send both leaders", "Both attend and both speak, which pleases voters but confuses foreign partners.")
                    .does(&[Now(Prestige, -2), Now(Approval, 3), Now(Cash, -2)]).then("chair", 700, 1100),
                choose("Ask the constitutional committee", "Parliament's legal committee will define who represents the country.")
                    .pay(5, 0).odds(58, Desk, &[(Over(G::Legitimacy, 70), 10, "high public trust in institutions")], &[Legit(6), Now(Administration, 2)], &[Now(LegislativeSupport, -5), Legit(-2)]).then("chair", 700, 1100),
            ]),
        step("chair", "Two Leaders, One Seat", "users",
            "For the third time the president and the prime minister have both arrived at a European summit where each country has one seat. Newspapers at home are printing the photographs, and foreign partners ask who speaks for Finland.",
            &[
                choose("Give the seat to the prime minister", "The cabinet leads on all European matters, and the president keeps ceremonial duties abroad.")
                    .does(&[Now(Administration, 2), Mood(Of::CivilService, 4), Now(Approval, -3)]),
                choose("Divide the roles by subject", "The president attends only when security and war are on the agenda.")
                    .pay(10, 0).odds(55, Home, &[(Did("fin_dove"), 9, "voters value the president's peace role"), (Did("fin_front"), -6, "the cabinet is used to leading alone")], &[Legit(6), Now(Prestige, 5)], &[Legit(-4), Now(LegislativeSupport, -4)]),
                choose("Hold a vote on abolishing one office", "Ask voters to simplify the system, although both office-holders will campaign against it.")
                    .only(VOTE).pay(15, 2).odds(38, Home, &[], &[Legit(8), Now(Administration, 3)], &[Votes(-8), Now(Approval, -4)]),
                choose("Confirm a single leader", "One person represents the state everywhere, with no rival office.")
                    .only(CLOSED).does(&[Loyal(5), Legit(-4), Now(Prestige, -3)]),
            ]).echo(&[(Did("fin_village"), "Rural voters say the quarrel over summits has distracted the government from their villages.")]),
    ]),
    chain("fin_atom", "The Fifth Reactor", Nation("FIN"), &[Over(G::Course, 1)], &[
        step("ask", "The Reactor Application", "atom",
            "A power company owned by the paper industry has applied to build a fifth nuclear reactor. It promises cheap electricity for industry. The Greens threaten to leave the cabinet if the government approves.",
            &[
                choose("Approve the reactor", "Industry gains secure power, while the Greens and environmental groups protest.")
                    .pay(10, 10).does(&[Now(EnergyCapacity, 4), Mood(Of::Business, 6), Mood(Of::Labour, 4), Mood(Of::Civic, -9), Now(LegislativeSupport, -4)]).mark("fin_atom_yes").then("weld", 900, 1500),
                choose("Invest in wood and wind instead", "Sawmills and environmental groups are pleased, but paper mills expect higher costs.")
                    .pay(5, 8).does(&[Mood(Of::Civic, 8), Mood(Of::Farmers, 4), Mood(Of::Business, -7), Now(EnergyCapacity, 2)]).mark("fin_atom_no").then("weld", 900, 1500),
                choose("Order a further study", "The decision is delayed, and investors grow impatient.")
                    .does(&[Mood(Of::Business, -3), Now(Administration, -1)]).then("weld", 900, 1500),
            ]),
        step("weld", "Winter Power Shortage", "lightning",
            "A long cold spell of minus thirty-four degrees has pushed electricity demand to a record. There is almost no wind, and the rivers are low. The grid operator can buy more power from Russia or ask the public to save.",
            &[
                choose("Buy more power from Russia", "Supply is secure for now, but the military warns of growing dependence.")
                    .pay(0, 8).does(&[With("RUS", 5), Now(EnergyCapacity, 2), Mood(Of::Security, -5)]).mark("fin_cable").then("cave", 900, 1500),
                choose("Ask households to save power", "The president and ministers call on the public to turn down the heating.")
                    .odds(62, Home, &[(Did("fin_atom_no"), 8, "voters chose this energy policy")], &[Legit(5), Now(Approval, 4)], &[Now(Approval, -5), Mood(Of::Business, -5)]).then("cave", 900, 1500),
                choose("Ration power to paper mills", "Mills shut down in turn, and industry carries the cost of the shortage.")
                    .does(&[Mood(Of::Business, -5), Mood(Of::Labour, -3), Unrest(-1)]).then("cave", 900, 1500),
            ]),
        step("cave", "Storing Nuclear Waste", "hourglass",
            "The existing reactors have produced waste that must be kept safe for a hundred thousand years. Geologists have found suitable bedrock for a repository. A committee must decide how the site is to be marked and managed for future generations.",
            &[
                choose("Fund a long-term warning system", "Pay for research on markings that people in the distant future could understand.")
                    .pay(5, 6).does(&[Legit(4), Now(Prestige, 3), Science(20), Mood(Of::Civic, -3)]),
                choose("Seal the site without markings", "Close the repository and let the forest cover it, as some experts advise.")
                    .does(&[Now(Administration, 1), Mood(Of::Civic, -4), Mood(Of::Faith, 2)]),
                choose("Accept foreign waste for payment", "Earn a large sum by storing other countries' waste, despite public doubts.")
                    .pay(10, 0).odds(40, Abroad, &[(Did("fin_atom_yes"), 10, "the region already accepts nuclear work")], &[Now(Cash, 40), Now(Prestige, 4), Mood(Of::Civic, -8)], &[Now(Approval, -7), Mood(Of::Civic, -7)]),
            ]).echo(&[(Did("fin_cable"), "Power imports from Russia continue, but the price has begun to rise.")]),
    ]),
    chain("fin_phone", "The Telephone Industry", Nation("FIN"), &[Over(G::Course, 1)], &[
        step("shares", "The Share Price Boom", "coins",
            "Shares in the leading telephone maker have made many ordinary employees rich, and the tax revenue has filled the treasury. The finance minister warns that the budget now depends heavily on the fortunes of a single company.",
            &[
                choose("Place the windfall in a fund", "Save the extra revenue by law, although voters would prefer to see it spent.")
                    .pay(15, 0).does(&[For(Income, 10, 1800), Now(Approval, -4), Legit(3), Mood(Of::Labour, -3)]).mark("fin_fund").then("tune", 700, 1200),
                choose("Cut taxes while revenue is high", "Voters and business welcome it, but future budgets will be tighter.")
                    .does(&[Now(Approval, 5), Mood(Of::Business, 6), For(Income, -8, 1400), Mood(Of::Labour, -2)]).then("tune", 700, 1200),
                choose("Train ten thousand more engineers", "Expand technical universities to support the industry, with less for the countryside.")
                    .pay(5, 14).does(&[Science(60), Mood(Of::Professionals, 6), Mood(Of::Farmers, -4)]).mark("fin_engineers").then("tune", 700, 1200),
            ]),
        step("tune", "Pressure from the Leading Firm", "music",
            "The telephone maker now provides about a quarter of the country's exports. Its directors have asked the government for more favourable tax rules. They point out that other countries would welcome their headquarters.",
            &[
                choose("Grant the tax rule", "The firm invests more at home, but critics accuse the government of favouritism.")
                    .does(&[Plant(Good::Electronics, 1), Mood(Of::Business, 6), Legit(-6), Mood(Of::Labour, -4)]).mark("fin_tea").then("quiet", 1100, 1800),
                choose("Refuse special treatment", "Apply the same rules to every company and accept the risk that jobs move abroad.")
                    .odds(58, Home, &[(Did("fin_fund"), 9, "the budget does not depend on the firm")], &[Legit(6), Now(Prestige, 3), Mood(Of::Labour, 4)], &[Plant(Good::Electronics, -1), Mood(Of::Business, -7)]).then("quiet", 1100, 1800),
                choose("Support smaller competitors", "Fund about forty new technology firms to reduce dependence on one company.")
                    .pay(5, 10).does(&[Plant(Good::Services, 1), Mood(Of::Professionals, 5), Mood(Of::Business, -4)]).mark("fin_basement").then("quiet", 1100, 1800),
            ]),
        step("quiet", "The Factory Loses Work", "factory",
            "Rival telephones without keypads have taken much of the market. The main factory has cut its shifts, and experienced workers are losing their jobs. The town hall asks the government for help.",
            &[
                choose("Retrain the workers", "Move their skills into medical instruments and other precision industries.")
                    .pay(8, 16).odds(60, Desk, &[(Did("fin_engineers"), 10, "enough trained teachers"), (Did("fin_basement"), 9, "new firms are hiring")], &[Plant(Good::Pharma, 1), Plant(Good::Services, 1), People(Folk::Workers, 9), Unrest(-4)], &[People(Folk::Workers, -5), Now(Approval, -3)]),
                choose("Buy the factory for the state", "Protect the site and some jobs, although no new use has been found yet.")
                    .pay(0, 14).does(&[Mood(Of::Labour, 7), Legit(-2), Mood(Of::Business, -4)]),
                choose("Offer no special help", "Leave the workers to regular unemployment benefits and spare the budget.")
                    .does(&[People(Folk::Workers, -9), Unrest(4), Now(Approval, -3), Mood(Of::Business, 3)]),
            ]).echo(&[(Did("fin_tea"), "The directors who gained the tax rule have moved their headquarters abroad.")]),
    ]),
    chain("fin_school", "Life in the Far North", Nation("FIN"), &[Over(G::Course, 7)], &[
        step("roof", "A Village School Under Threat", "graduation",
            "A northern school with nine pupils faces closure. The council wants to save money by driving the children eighty kilometres to the next town. Parents and pupils have written to the government asking to keep it open.",
            &[
                choose("Keep the school open", "The village keeps its teachers, at a high cost per pupil.")
                    .pay(5, 10).does(&[Mood(Of::Farmers, 8), People(Folk::Farmers, 7), Now(Administration, -1), Mood(Of::Business, -3)]).mark("fin_school_stays").then("doctor", 500, 900),
                choose("Teach by video link", "Connect the school with city teachers to keep the pupils at home.")
                    .pay(0, 7).odds(56, Desk, &[(Over(G::Science, 60), 10, "good rural data networks")], &[Science(35), Mood(Of::Farmers, 5), Now(Administration, 1)], &[Mood(Of::Farmers, -6), People(Folk::Students, -4)]).mark("fin_cable_class").then("doctor", 500, 900),
                choose("Let the council close it", "The savings are real, but rural families feel abandoned.")
                    .does(&[For(Income, 4, 1200), Mood(Of::Farmers, -8), People(Folk::Farmers, -6)]).then("doctor", 500, 900),
            ]),
        step("doctor", "A Doctor from Abroad", "medic",
            "After a three-year search, the northern health centre has hired a doctor from Aleppo, who arrives with four children. Most residents are relieved. Some say openly that they would rather travel to a Finnish doctor.",
            &[
                choose("Speed up foreign qualifications", "Let one office check diplomas so that more foreign doctors can work here.")
                    .pay(8, 4).does(&[Mood(Of::Civic, 6), For(Income, 6, 1500), Mood(Of::Faith, -4), People(Folk::Minorities, 8), Now(Approval, -3)]).mark("fin_doctor").then("light", 500, 900),
                choose("Visit the village", "Meet residents and the new doctor in person to calm the dispute.")
                    .odds(60, Home, &[(Did("fin_school_stays"), 9, "the school still brings the village together")], &[Unrest(-5), Now(Approval, 4)], &[Now(Approval, -3), Mood(Of::Civic, -3)]).then("light", 500, 900),
                choose("Pay more to doctors from home", "Limit recruitment abroad and raise salaries, although few candidates apply.")
                    .does(&[Now(Approval, 4), Mood(Of::Civic, -6), With("DEU", -3), For(Income, -4, 1000)]).then("light", 500, 900),
            ]),
        step("light", "Tourism on Reindeer Land", "globe",
            "Hotels for visitors who want to see the northern lights are being built on Sámi herding land. Investors want an airport and more building plots. The herders ask for a clear rule on where building is allowed.",
            &[
                choose("Let the herders decide", "Give Sámi herders control over land use, even though decisions will take longer.")
                    .pay(10, 0).does(&[People(Folk::Minorities, 11), Legit(4), Mood(Of::Business, -6)]),
                choose("Build an airport and share income", "Expand winter tourism and pay part of the revenue to local communities.")
                    .pay(0, 12).odds(58, Desk, &[(Did("fin_doctor"), 7, "the village has a doctor for visitors")], &[For(Income, 12, 1800), Mood(Of::Farmers, 5), Region("east_asia", 2)], &[Now(Cash, -8), Mood(Of::Civic, -5)]),
                choose("Leave it to the market", "Investors build freely, and the herders lose grazing land.")
                    .does(&[For(Income, 6, 1200), People(Folk::Minorities, -8), Mood(Of::Civic, -4)]),
            ]).echo(&[(Did("fin_cable_class"), "Former pupils of the video classes now work for the region's tourism companies.")]),
    ]),
    chain("fin_border", "The Russian Border", Nation("FIN"), &[Over(G::Course, 2)], &[
        step("elk", "An Incident at the Border", "shield",
            "A wounded elk has crossed the Russian border near a guard post in Karelia. The commanders on both sides have no agreed procedure for such cases. They have asked their capitals whether they may settle local incidents directly.",
            &[
                choose("Sign a treaty on border incidents", "Agree common rules on wildlife, forest fires and rescue with Russia.")
                    .pay(10, 0).does(&[With("RUS", 7), Now(Tension, -1), Mood(Of::Security, -4)]).mark("fin_elk").then("trucks", 700, 1200),
                choose("Leave it to local commanders", "The guards settle the matter themselves and keep their good contacts.")
                    .does(&[With("RUS", 2), Mood(Of::Security, 2)]).then("trucks", 700, 1200),
                choose("Apply border rules strictly", "Allow no exceptions, which pleases the military but annoys Moscow.")
                    .does(&[With("RUS", -5), Mood(Of::Security, 5), Now(Readiness, 2)]).mark("fin_rules").then("trucks", 700, 1200),
            ]),
        step("trucks", "Queues at the Crossing", "jeep",
            "The queue of lorries at the main eastern crossing has reached fifty kilometres. Drivers wait for days, and exporters complain about lost orders and corrupt inspections on the Russian side.",
            &[
                choose("Build a larger joint crossing", "Share the cost of new lanes and scanners with Russia.")
                    .pay(8, 12).odds(56, Abroad, &[(Did("fin_elk"), 11, "a working border treaty already exists")], &[For(Income, 10, 1500), With("RUS", 5)], &[Now(Cash, -8), With("RUS", -3)]).then("night", 1000, 1700),
                choose("Move the trade to sea routes", "Expand the harbours and rely less on the land border.")
                    .pay(0, 8).does(&[Now(Navy, 2), Mood(Of::Business, -4), With("RUS", -4), Mood(Of::Security, 4)]).mark("fin_sea").then("night", 1000, 1700),
                choose("Leave the crossing as it is", "Trade continues to suffer from delays.")
                    .does(&[For(Income, -4, 900), Mood(Of::Business, -3), With("RUS", 1)]).then("night", 1000, 1700),
            ]),
        step("night", "A Reservist's Question", "star",
            "A reserve sergeant has written to a national newspaper. She asks whether any other country would help Finland if it were attacked. The letter has started a public debate about defence and alliances.",
            &[
                choose("Expand reserve training", "Call up more reservists for exercises and rely on national strength.")
                    .pay(5, 14).does(&[Now(Army, 5), Now(Readiness, 5), Mood(Of::Security, 6), Mood(Of::Civic, -3)]),
                choose("Train with Sweden and Norway", "Hold regular joint exercises with the Nordic neighbours, which Moscow dislikes.")
                    .pay(10, 5).does(&[Land("SWE", 8, 0), Land("NOR", 6, 0), Now(Readiness, 3), With("RUS", -4)]),
                choose("Admit that help is uncertain", "Tell the public plainly that no country is bound to come.")
                    .odds(52, Home, &[(Did("fin_elk"), 9, "years of calm on the border"), (Did("fin_rules"), -5, "recent disputes at the border")], &[Legit(6), Now(Approval, 3)], &[Now(Approval, -5), Mood(Of::Security, -6)]),
            ]).echo(&[(Did("fin_sea"), "Freight has moved to the harbours, and the coast guard asks for more patrol ships.")]),
    ]).again(18),
];
