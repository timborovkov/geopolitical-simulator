//! Italy.
//!
//! Background around 1 January 2000: governments lasted about a year, public debt was
//! larger than the economy, half the country's workshops belonged to families, the
//! south had far more unemployed than the north, births were among the fewest in the
//! world, the judges were still at war with organised crime and with politicians, and
//! boats crossed the Adriatic from Albania. The rest is fiction.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("ita_majority", "A Narrow Majority", Nation("ITA"), &[Over(G::Course, 1)], &[
        step("pivot", "Three Votes in the Senate", "vault",
            "The government's majority in the Senate is only three votes. One senator is ill, one wants a harbour for his home region, and one is considering a change of party. The next important vote is close.",
            &[
                choose("Fund the harbour", "Secure one vote with a project that few experts consider necessary.")
                    .pay(0, 14).does(&[Now(LegislativeSupport, 6), Legit(-4), Now(Administration, -1)]).mark("ita_harbour").then("small", 500, 900),
                choose("Call a confidence vote", "Force every senator to choose between the government and new elections.")
                    .only(VOTE).pay(15, 0).odds(55, Home, &[(Over(G::Approval, 50), 10, "senators fear an election")], &[Now(LegislativeSupport, 7), Votes(8), Legit(3)], &[Now(LegislativeSupport, -7), Votes(-6)]).then("small", 500, 900),
                choose("Dissolve the Senate", "Abolish the chamber and rule without it.")
                    .only(CLOSED).does(&[Loyal(6), Legit(-6), Mood(Of::Civic, -7)]).then("small", 500, 900),
                choose("Seek opposition votes", "Offer concessions to the other side in return for support.")
                    .does(&[Now(LegislativeSupport, 4), Mood(Of::Business, 4), Mood(Of::Labour, -5)]).then("small", 500, 900),
            ]),
        step("small", "A Small Party's Demand", "users",
            "A small party with eight deputies threatens to leave the coalition unless it receives a ministry. Without it, the government could fall. Larger partners are tired of repeated demands.",
            &[
                choose("Give it a minor ministry", "The coalition holds, and the administration becomes more complicated.")
                    .does(&[Now(LegislativeSupport, 4), Now(Administration, -2)]).then("reform", 600, 1000),
                choose("Raise the electoral threshold", "Change the law so that very small parties no longer enter parliament.")
                    .only(VOTE).pay(20, 0).odds(48, Home, &[(Did("ita_harbour"), -10, "criticism of the harbour deal")], &[Legit(5), Votes(7), Now(Administration, 2)], &[Now(LegislativeSupport, -6), Votes(-5)]).then("reform", 600, 1000),
                choose("Let the party leave", "Refuse the demand and hope that some of its deputies stay.")
                    .odds(50, Luck, &[], &[Legit(4), Now(Approval, 2)], &[Now(LegislativeSupport, -8)]).then("reform", 600, 1000),
            ]),
        step("reform", "Reform of Parliament", "scales",
            "Two chambers with equal powers must approve every law in identical form. Bills often pass back and forth for months. Several commissions have recommended reform, but none has been carried out.",
            &[
                choose("Reduce the Senate's powers", "Put a constitutional reform to parliament and the voters.")
                    .only(VOTE).pay(25, 0).odds(42, Home, &[(Over(G::Legitimacy, 65), 12, "public trust in constitutional reform")], &[Now(Administration, 6), Legit(6), Votes(10)], &[Votes(-14), Legit(-4)]),
                choose("Rewrite the rules by decree", "Impose a new constitution without parliament's consent.")
                    .only(CLOSED).pay(5, 0).does(&[Now(Administration, 3), Loyal(3), Legit(-5)]),
                choose("Keep the present system", "The founders wanted strong checks on government after the dictatorship.")
                    .does(&[Legit(2), Now(Administration, -1), Mood(Of::Civic, 3)]),
            ]).echo(&[(Did("ita_harbour"), "The new harbour has been completed but is hardly used.")]),
    ]).driven(&[(Under(G::Approval, 42), 6)]).again(12),
    chain("ita_workshop", "Craft Industry Under Pressure", Nation("ITA"), &[Over(G::Course, 2)], &[
        step("tap", "Cheap Imports from China", "gear",
            "A valley near Brescia lives from the production of taps and valves. Imports from China now sell for a third of the price. The oldest manufacturers ask the government for protection or help.",
            &[
                choose("Seek European tariffs", "Persuade Brussels to restrict imports, at the risk of a dispute with Beijing.")
                    .pay(20, 0).odds(50, Abroad, &[(Likes("DEU", 45), 8, "German industry shares your concern")], &[Mood(Of::Labour, 7), Mood(Of::Business, 4), With("CHN", -7)], &[With("CHN", -5), Now(Prestige, -2)]).mark("ita_wall").then("heirs", 600, 1000),
                choose("Invest in quality and design", "Fund a design school and laboratories for better products.")
                    .pay(5, 18).does(&[Science(50), Plant(Good::Machinery, 1), Mood(Of::Business, 4)]).mark("ita_school").then("heirs", 600, 1000),
                choose("Move production to Romania", "Firms cut costs, and many workers in the valley lose their jobs.")
                    .does(&[For(Income, 12, 1200), Land("ROU", 8, 2), People(Folk::Workers, -7)]).mark("ita_moved").then("heirs", 600, 1000),
            ]),
        step("heirs", "Family Firms Without Heirs", "users",
            "Many founders of family firms are reaching old age without an agreed successor. Tens of thousands of companies face sale or closure. Business associations ask for a clear policy.",
            &[
                choose("Cut tax on family handovers", "Heirs who continue the business pay no inheritance tax.")
                    .pay(0, 14).does(&[Mood(Of::Business, 8), For(Income, 8, 1500), Mood(Of::Labour, -4)]).then("label", 600, 1000),
                choose("Help workers buy their firms", "Offer loans and guarantees to employees who take over.")
                    .pay(10, 12).odds(52, Desk, &[(Did("ita_school"), 10, "well-trained foremen")], &[Mood(Of::Labour, 9), People(Folk::Workers, 7), Legit(3)], &[Now(Cash, -8), Mood(Of::Business, -5)]).then("label", 600, 1000),
                choose("Arrange sales to allies", "Businessmen close to the government take over the best firms.")
                    .only(CLOSED).does(&[Loyal(6), Now(Cash, 6), Legit(-4)]).then("label", 600, 1000),
                choose("Leave it to the families", "Avoid interference, although many firms will disappear.")
                    .does(&[For(Income, -7, 1000)]).then("label", 600, 1000),
            ]),
        step("label", "The Made in Italy Label", "seal",
            "Some firms import finished goods, add a final part and sell them as Italian products. Traditional manufacturers call for a stricter rule. Importers warn of higher prices.",
            &[
                choose("Require full production at home", "The label gains value, and importers lose business.")
                    .pay(10, 0).does(&[Plant(Good::Consumer, 2), Now(Prestige, 3), Mood(Of::Business, -5), With("CHN", -3)]),
                choose("Accept a partial rule", "Require at least two steps of production in Italy.")
                    .does(&[For(Income, 6, 900), Now(Prestige, -1)]),
                choose("Consult consumers", "A public survey is popular but does not settle the matter.")
                    .only(VOTE).does(&[Votes(5), Mood(Of::Civic, 3), For(Income, -3, 700)]),
            ]).echo(&[(Did("ita_moved"), "Factories in Romania have asked for the right to use the label as well."), (Did("ita_wall"), "Since the tariffs, more imported goods are being finished in Italy to avoid them.")]),
    ]).driven(&[(Cheap(Good::Consumer, 95), 8)]),
    chain("ita_landing", "Arrivals by Sea", Nation("ITA"), &[Over(G::Course, 1)], &[
        step("night", "A Boat in Distress", "anchor",
            "A boat with three hundred and ten people and no working engine is drifting near a small Italian island. The closest patrol ship is an hour away. Italy and Malta disagree over who is responsible for the rescue.",
            &[
                choose("Bring them to Italy", "Rescue the passengers and provide emergency care on the island.")
                    .pay(0, 6).does(&[With("all", 2), Mood(Of::Faith, 7), Mood(Of::Civic, 6), Now(Approval, -3)]).mark("ita_soup").then("island", 400, 800),
                choose("Return the boat to open sea", "Tow it out of Italian waters, despite the danger to the passengers.")
                    .does(&[With("all", -3), Now(Approval, 3), Mood(Of::Faith, -8), Mood(Of::Security, 4)]).mark("ita_line").then("island", 400, 800),
                choose("Work with North African states", "Offer Libya and Tunisia patrol boats and money to prevent departures.")
                    .pay(15, 10).odds(50, Abroad, &[], &[Land("LBY", 7, 0), Land("TUN", 5, 2), Now(Approval, 2)], &[Land("LBY", -6, 0), Now(Prestige, -4)]).then("island", 400, 800),
            ]),
        step("island", "An Overcrowded Island", "people",
            "The small island cannot cope with the number of arrivals. Its mayor has come to Rome with unpaid bills and the resignation of the only doctor. He asks for a lasting solution.",
            &[
                choose("Open a centre on the mainland", "Provide medical care, legal advice and schooling at public expense.")
                    .pay(5, 18).does(&[Now(Administration, 2), Mood(Of::Civic, 5), Legit(4)]).then("fields", 600, 1000),
                choose("Divide them among the regions", "Ask all twenty regions to take a share.")
                    .pay(20, 0).odds(46, Desk, &[(Did("ita_soup"), 8, "parishes offer support")], &[Legit(5), Now(Administration, 1)], &[Mood(Of::Farmers, -6), Now(LegislativeSupport, -5)]).then("fields", 600, 1000),
                choose("Tighten controls and detention", "Discourage new arrivals, while conditions on the island remain poor.")
                    .does(&[Mood(Of::Security, 5), With("all", -2), Mood(Of::Civic, -5), Now(Approval, 2)]).then("fields", 600, 1000),
            ]),
        step("fields", "Farm Workers Without Papers", "grains",
            "Migrants without papers harvest tomatoes in Apulia for very low pay and live in huts without water. A labour inspector has documented the abuses. Farmers say that legal wages would drive up prices.",
            &[
                choose("Grant work permits", "Workers gain legal protection, and farmers pay higher wages.")
                    .pay(15, 0).does(&[Legit(5), Mood(Of::Labour, 6), Mood(Of::Farmers, -7), For(Income, 7, 1500)]),
                choose("Prosecute the gang leaders", "Target the criminal networks that control the harvest.")
                    .pay(10, 5).odds(54, Desk, &[], &[Legit(6), Mood(Of::Civic, 6), Now(Administration, 1)], &[Legit(-3), Now(FoodCapacity, -2)]),
                choose("Take no action", "Food stays cheap, and the abuses continue.")
                    .does(&[Mood(Of::Farmers, 5), Legit(-4), For(Income, 4, 700)]),
            ]).echo(&[(Did("ita_line"), "Survivors of the boat that was turned back have given evidence to the press."), (Did("ita_soup"), "Some of the people rescued that night now work legally on the farms.")]),
    ]),
    chain("ita_cradle", "An Ageing Country", Nation("ITA"), &[Over(G::Course, 10)], &[
        step("bell", "A Village School Closes", "graduation",
            "A mountain village in Molise has only one schoolchild left, and its school is due to close after a hundred and forty years. Hundreds of villages face the same future. Mayors ask for help to attract young families.",
            &[
                choose("Support families who move in", "Offer empty houses for one euro and grants for repairs.")
                    .pay(5, 18).odds(50, Desk, &[(Over(G::Administration, 80), 8, "efficient land registry")], &[For(PublicMood, 1, 900), Mood(Of::Farmers, 6), Now(Approval, 4)], &[Now(Approval, -2), Mood(Of::Civic, -3)]).mark("ita_euro_house").then("nurse", 600, 1000),
                choose("Expand child benefits", "Fund nurseries and payments for families across the whole country.")
                    .pay(0, 24).does(&[Mood(Of::Faith, 6), Mood(Of::Labour, 5), People(Folk::Workers, 5), For(Income, -4, 1000)]).mark("ita_nursery").then("nurse", 600, 1000),
                choose("Close the school", "Save money and transport the last pupil to the next town.")
                    .does(&[Now(Administration, 1), Mood(Of::Farmers, -5), Now(Approval, -2)]).then("nurse", 600, 1000),
            ]),
        step("nurse", "Care Workers from Abroad", "medic",
            "About a million elderly Italians are cared for at home by women from Ukraine, Moldova and Peru, most of them without contracts. When a carer has to leave, relatives often stop working. Families ask for a legal arrangement.",
            &[
                choose("Legalise their employment", "Offer contracts, residence papers and pension rights.")
                    .pay(15, 0).does(&[Legit(5), Land("UKR", 6, 0), Mood(Of::Labour, 6), For(Income, -4, 900), Now(Approval, -2)]).mark("ita_papers").then("vote", 600, 1000),
                choose("Build public care homes", "Provide more places for the elderly at public expense.")
                    .pay(0, 25).does(&[People(Folk::Pensioners, 9), Now(Administration, 1), Mood(Of::Faith, -4)]).then("vote", 600, 1000),
                choose("Leave it to families", "The state saves money, and many relatives give up their jobs.")
                    .does(&[For(Income, -8, 900), Mood(Of::Faith, 3), Mood(Of::Professionals, -5)]).then("vote", 600, 1000),
            ]),
        step("vote", "Pensions and the Young", "hourglass",
            "The pension office reports that there will soon be too few workers to support the growing number of pensioners. Young people complain that they pay for a system from which they will not benefit. Unions reject any cuts.",
            &[
                choose("Raise the pension age", "Make people work two years longer, despite protests.")
                    .pay(20, 0).odds(45, Home, &[(Over(G::Legitimacy, 60), 10, "the public trusts your figures"), (Did("ita_papers"), 6, "migrant workers now contribute")], &[For(Income, 18, 2400), Legit(4), Science(40)], &[Unrest(9), Now(Approval, -7)]),
                choose("Lower the voting age to sixteen", "Give young people more influence over long-term decisions.")
                    .only(VOTE).pay(15, 0).does(&[People(Folk::Students, 10), Votes(4), Now(LegislativeSupport, -4), Legit(3)]),
                choose("Postpone the reform", "Pensioners are satisfied, and the deficit keeps growing.")
                    .does(&[People(Folk::Pensioners, 5), For(Income, -9, 1800), Legit(-2)]),
            ]).echo(&[(Did("ita_euro_house"), "New families have settled in the village in Molise."), (Did("ita_nursery"), "Parents have presented a petition in support of the new nurseries.")]),
    ]).again(20),
];
