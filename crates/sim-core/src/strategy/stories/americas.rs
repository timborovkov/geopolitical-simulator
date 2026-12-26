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
    chain("usa_surplus", "The Budget Surplus", Nation("USA"), &[], &[
        step("jar", "How to Use the Surplus", "coins",
            "For the first time in a generation, the federal government collects more than it spends. Some want lower taxes, others want to protect pensions or repair infrastructure. Congress is waiting for the president's proposal.",
            &[
                choose("Cut taxes", "Return the money to taxpayers, which will reduce future revenue.")
                    .does(&[Votes(10), Mood(Of::Business, 8), For(Income, -10, 1800), People(Folk::Owners, 5)]).mark("usa_taxcut").then("bill", 700, 1100),
                choose("Reserve it for pensions", "Protect the surplus by law for the retirement of a large generation.")
                    .pay(20, 0).does(&[People(Folk::Pensioners, 7), Legit(4), For(Income, 4, 1800)]).mark("usa_box").then("bill", 700, 1100),
                choose("Repair infrastructure", "Invest in bridges, roads and public works.")
                    .pay(5, 20).does(&[For(Income, 8, 2200), Mood(Of::Labour, 6)]).then("bill", 700, 1100),
            ]),
        step("bill", "The Deficit Returns", "warning",
            "The surplus has disappeared, and the budget is in deficit again. The two parties blame each other. The budget office warns that the gap will widen every year without new measures.",
            &[
                choose("Seek a budget compromise", "Combine higher taxes and lower spending in a single agreement.")
                    .pay(30, 0).odds(42, Circle, &[(Did("usa_box"), 12, "both parties backed the pension fund"), (Did("usa_taxcut"), -6, "few will reverse the tax cut")], &[For(Income, 14, 2200), Legit(6), Now(LegislativeSupport, 4)], &[Now(LegislativeSupport, -7), Now(Approval, -2)]).then("ceiling", 800, 1300),
                choose("Borrow more money", "Sell government bonds to investors in China and Japan.")
                    .does(&[Now(Cash, 25), For(Income, -8, 1800), With("CHN", 2), With("JPN", 2)]).mark("usa_borrow").then("ceiling", 800, 1300),
                choose("Cut smaller programmes", "Reduce rural clinics, inspections and other services with few defenders.")
                    .does(&[For(Income, 5, 1200), Now(Administration, -2), People(Folk::Precarious, -5)]).then("ceiling", 800, 1300),
            ]),
        step("ceiling", "The Debt Ceiling", "clock",
            "Congress must raise the legal limit on borrowing so that the government can pay its bills. The opposition demands spending cuts in return. Public offices and national parks have begun to close.",
            &[
                choose("Refuse to negotiate", "Insist that Congress pay for spending it has already approved.")
                    .odds(55, Circle, &[(Over(G::Approval, 55), 8, "the public blames Congress")], &[Legit(4), Votes(8)], &[Now(Approval, -4), For(Income, -8, 360), Now(Prestige, -4)]),
                choose("Offer concessions", "Accept some of the opposition's projects in return for a vote.")
                    .pay(20, 0).does(&[Now(LegislativeSupport, 4), Mood(Of::Civic, -5)]),
                choose("Appeal to the voters", "Ask the public to elect a more cooperative Congress.")
                    .does(&[Now(LegislativeSupport, -5), Votes(3), Legit(-2)]),
            ]).echo(&[(Did("usa_borrow"), "Foreign creditors are asking questions about the state of the budget.")]),
    ]),
    chain("usa_gasoline", "Energy and the Gulf", Nation("USA"), &[Over(G::Course, 1)], &[
        step("pump", "Rising Petrol Prices", "drop",
            "Petrol prices are rising, and voters blame the president. Oil companies ask for permission to drill in protected areas. Others call for more efficient cars or for pressure on oil-producing states.",
            &[
                choose("Expand domestic drilling", "Open protected areas in Alaska and offshore, against environmental protest.")
                    .does(&[Plant(Good::Oil, 1), Mood(Of::Business, 6), Mood(Of::Civic, -9)]).mark("usa_drill").then("rock", 800, 1300),
                choose("Require more efficient cars", "Set stricter fuel standards, which domestic car makers resist.")
                    .pay(20, 0).does(&[Now(EnergyCapacity, 5), Mood(Of::Business, -5), Mood(Of::Civic, 7), With("JPN", 3), Plant(Good::Vehicles, -1)]).mark("usa_thrifty").then("rock", 800, 1300),
                choose("Ask Saudi Arabia to produce more", "Use close ties with Riyadh to lower prices.")
                    .pay(15, 0).odds(60, Abroad, &[(Likes("SAU", 25), 12, "good relations with Riyadh")], &[Now(Approval, 3), With("SAU", 5)], &[Now(Approval, -3)]).then("rock", 800, 1300),
            ]),
        step("rock", "Shale Oil and Gas", "gear",
            "A new method makes it possible to extract oil and gas from shale rock. It promises large supplies and jobs. Residents near the first wells report polluted drinking water.",
            &[
                choose("Allow rapid expansion", "Let companies drill with few restrictions.")
                    .odds(65, Luck, &[(Did("usa_drill"), 10, "experienced drilling crews"), (Dear(Good::Oil, 110), 10, "high oil prices")], &[Plant(Good::Oil, 3), Plant(Good::Gas, 3), For(Income, 10, 1800)], &[Mood(Of::Civic, -10), Now(Cash, -5), Now(Approval, -2)]).mark("usa_shale").then("sheikhs", 900, 1400),
                choose("Allow it under inspection", "Set rules on water and safety, at the cost of slower growth.")
                    .pay(10, 5).does(&[Plant(Good::Oil, 1), Plant(Good::Gas, 2), Legit(3)]).mark("usa_shale").then("sheikhs", 900, 1400),
                choose("Ban it for now", "Wait until the effects on water and health are known.")
                    .does(&[Mood(Of::Civic, 8), Mood(Of::Business, -8), Votes(-4)]).then("sheikhs", 900, 1400),
            ]),
        step("sheikhs", "Troops in the Gulf", "globe",
            "American warships and forty thousand troops protect the oil routes of the Persian Gulf. The United States now depends less on this oil. Advisers ask whether the deployment is still justified.",
            &[
                choose("Withdraw half the forces", "Save money and accept greater instability in the region.")
                    .pay(10, 0).does(&[Now(Cash, 20), Heat(At::Gulf, 10), With("SAU", -10), Mood(Of::Civic, 6), Region("middle_east", -4)]),
                choose("Ask allies to share the cost", "Request payment from Japan and Germany, which depend on Gulf oil.")
                    .odds(45, Abroad, &[(Did("usa_shale"), 12, "you no longer depend on Gulf oil")], &[Now(Cash, 15), Now(Prestige, 4)], &[With("JPN", -5), With("DEU", -5)]),
                choose("Keep the forces in place", "Maintain security in the region at the present cost.")
                    .does(&[Now(Readiness, 3), With("SAU", 4), For(Income, -4, 900)]),
            ]).echo(&[(Did("usa_thrifty"), "Thanks to efficient cars, the country uses less oil than ten years ago.")]),
    ]).driven(&[(Dear(Good::Oil, 112), 15)]),
    chain("usa_mill", "Industrial Decline", Nation("USA"), &[Over(G::Course, 2)], &[
        step("whistle", "A Steel Mill Closes", "factory",
            "A steel mill in an Ohio river town has closed because imported steel is much cheaper. Thousands of families depended on it. Workers ask for protection, while manufacturers want cheap steel.",
            &[
                choose("Impose tariffs on steel", "Protect the mills, at the expense of car makers and trading partners.")
                    .does(&[Plant(Good::Steel, 1), Plant(Good::Vehicles, -1), Mood(Of::Labour, 8), With("CHN", -6), With("JPN", -5), With("DEU", -4)]).mark("usa_tariff").then("diner", 800, 1200),
                choose("Fund retraining", "Pay for courses and support wages in new jobs.")
                    .pay(5, 18).odds(50, Desk, &[], &[People(Folk::Workers, 7), Science(40)], &[People(Folk::Workers, -4), Legit(-2)]).mark("usa_retrain").then("diner", 800, 1200),
                choose("Help workers buy the mill", "Provide a loan so that employees can run it themselves.")
                    .only(VOTE).pay(5, 8).odds(48, Desk, &[], &[Plant(Good::Steel, 1), Mood(Of::Labour, 9), Votes(7)], &[Mood(Of::Labour, -4)]).then("diner", 700, 1100),
                choose("Nationalise the mill", "Reopen it under state ownership, at a loss.")
                    .only(CLOSED).pay(5, 14).does(&[Plant(Good::Steel, 1), Mood(Of::Labour, 8), Mood(Of::Business, -8), Loyal(2)]).then("diner", 700, 1100),
                choose("Leave it to the market", "Accept the closure and rely on growth elsewhere.")
                    .does(&[Mood(Of::Business, 5), People(Folk::Workers, -8), For(Income, 5, 1200)]).then("diner", 700, 1100),
            ]),
        step("diner", "The Painkiller Crisis", "medic",
            "Addiction to prescription painkillers is spreading in former industrial towns. Doctors report a sharp rise in deaths. Much of the supply comes from companies that marketed the drugs as harmless.",
            &[
                choose("Sue the manufacturers", "Seek compensation in court from wealthy companies.")
                    .pay(20, 0).odds(52, Desk, &[], &[Now(Cash, 12), Legit(5), Plant(Good::Pharma, -1)], &[Legit(-3), Mood(Of::Business, -4)]).then("rally", 800, 1200),
                choose("Fund treatment clinics", "Treat addiction as an illness and support patients.")
                    .pay(5, 15).does(&[People(Folk::Workers, 6), People(Folk::Precarious, 6), Legit(3)]).then("rally", 800, 1200),
                choose("Impose longer sentences", "Punish dealers and users more severely.")
                    .does(&[Votes(4), People(Folk::Precarious, -7), Mood(Of::Security, 4)]).then("rally", 700, 1100),
            ]),
        step("rally", "A Protest Movement", "megaphone",
            "A radio host is drawing large crowds in former industrial towns. He promises to bring back lost jobs and accuses both parties of betrayal. Your advisers disagree on how seriously to take him.",
            &[
                choose("Visit the town in person", "Meet residents and listen to their concerns.")
                    .pay(10, 0).odds(50, Home, &[(Did("usa_retrain"), 10, "some workers have found new jobs"), (Did("usa_tariff"), 8, "voters remember the steel tariff")], &[Votes(12), Legit(6), Unrest(-5)], &[Votes(-5), Now(Approval, -2)]),
                choose("Build a modern steel mill", "Replace the old plant with electric furnaces and new jobs.")
                    .pay(10, 25).does(&[Plant(Good::Steel, 2), Mood(Of::Labour, 9), Mood(Of::Civic, 4)]),
                choose("Defend free trade", "Explain its benefits, which persuades few of those who lost their jobs.")
                    .does(&[Votes(-10), Unrest(4), Mood(Of::Professionals, 3)]),
            ]),
    ]).driven(&[(Dislikes("CHN", 10), 4)]),
    chain("usa_envelope", "Health Insurance", Nation("USA"), &[Over(G::Course, 4)], &[
        step("kitchen", "Millions Without Insurance", "envelope",
            "The United States spends more on health than any other country, yet about forty million people have no insurance. Even people with a job struggle to pay hospital bills. Previous attempts at reform have failed.",
            &[
                choose("Insurance for everyone", "Attempt a comprehensive reform against strong resistance.")
                    .pay(35, 20).odds(48, Circle, &[(Over(G::Approval, 56), 8, "you are popular this year"), (Happy(Of::Business, 60), 5, "employers want lower health costs")], &[People(Folk::Precarious, 10), Legit(7), For(PublicMood, 3, 2000)], &[Votes(-12), Now(LegislativeSupport, -6), Now(Approval, -3)]).mark("usa_cover").then("court", 600, 1000),
                choose("Cover children and the elderly", "Take a smaller step that is easier to pass.")
                    .pay(15, 12).does(&[People(Folk::Pensioners, 6), Legit(3), Votes(4)]).then("court", 700, 1100),
                choose("Let the states experiment", "Give each state freedom to design its own system.")
                    .does(&[Mood(Of::Civic, -3), Now(LegislativeSupport, 3)]).then("court", 700, 1100),
            ]),
        step("court", "The Supreme Court Case", "gavel",
            "Opponents have challenged the health law before the Supreme Court. They argue that the government may not require citizens to buy insurance. A decision is expected soon.",
            &[
                choose("Defend the law in public", "Present the experiences of patients who benefit from it.")
                    .pay(15, 0).odds(60, Home, &[(Did("usa_cover"), 5, "millions are already insured")], &[Legit(5), People(Folk::Precarious, 5)], &[Legit(-6), People(Folk::Precarious, -5)]).then("price", 800, 1200),
                choose("Put pressure on the Court", "Suggest that the number of judges could be changed.")
                    .does(&[Legit(-8), Mood(Of::Civic, -6), Votes(3)]).then("price", 800, 1200),
                choose("Prepare a smaller law", "Have an alternative ready in case the Court rejects this one.")
                    .does(&[Now(Administration, 1), Now(Approval, -1)]).then("price", 800, 1200),
            ]),
        step("price", "The Price of Medicine", "flask",
            "Some medicines cost many times more in the United States than in Canada. Elderly patients are travelling across the border to buy them. Drug companies say that high prices pay for research.",
            &[
                choose("Negotiate national prices", "Use the government's buying power to demand lower prices.")
                    .pay(20, 0).does(&[People(Folk::Pensioners, 9), Votes(8), Mood(Of::Business, -8), Plant(Good::Pharma, -1)]),
                choose("Fund research directly", "Pay for new medicines with public money and hold the patents.")
                    .pay(5, 18).does(&[Science(120), Mood(Of::Professionals, 5)]),
                choose("Accept imports from Canada", "Allow patients to buy abroad without changing prices at home.")
                    .does(&[Now(Approval, -2), Land("CAN", 2, 0), Mood(Of::Business, 4)]),
            ]),
    ]),
    chain("usa_mirror", "Technology and Work", Nation("USA"), &[Over(G::Course, 10), Over(G::Science, 25)], &[
        step("valley", "The Power of Technology Firms", "cpu",
            "Five technology companies control much of the country's online trade, news and communication. They collect detailed data on almost every citizen. Congress has called their leaders to testify.",
            &[
                choose("Break up the companies", "Use competition law, as was done with oil and telephone monopolies.")
                    .pay(30, 0).odds(50, Desk, &[], &[For(Income, 10, 2000), Legit(6), Plant(Good::Electronics, 1)], &[Mood(Of::Business, -9), Plant(Good::Electronics, -1)]).then("shift", 800, 1200),
                choose("Regulate the use of data", "Set rules for privacy and consent.")
                    .pay(15, 0).does(&[Legit(4), Mood(Of::Civic, 7), Mood(Of::Business, -3)]).then("shift", 800, 1200),
                choose("Hold a public vote on privacy", "Let citizens decide how much data companies may collect.")
                    .only(VOTE).pay(5, 0).odds(60, Home, &[], &[Legit(6), Mood(Of::Civic, 8), Votes(4)], &[Votes(-4), Mood(Of::Business, 3)]).then("shift", 800, 1200),
                choose("Place officials in the companies", "Gain access to private data for the security services.")
                    .only(CLOSED).does(&[For(Covert, 14, 1500), Mood(Of::Civic, -9), Loyal(4), Mood(Of::Business, -3)]).then("shift", 800, 1200),
                choose("Leave them free to grow", "Support successful companies and accept their influence.")
                    .does(&[Plant(Good::Services, 2), Mood(Of::Business, 6), Mood(Of::Civic, -7), Legit(-2)]).then("shift", 800, 1200),
            ]),
        step("shift", "Driverless Lorries", "gear",
            "A driverless lorry has crossed an entire state for the first time. Three and a half million Americans work as drivers. Unions fear mass unemployment, while companies expect large savings.",
            &[
                choose("Tax machines, support people", "Use the revenue for payments to citizens.")
                    .pay(20, 10).does(&[People(Folk::Workers, 9), Votes(6), Mood(Of::Business, -8), For(Income, -4, 1200)]),
                choose("Allow it and fund retraining", "Gain productivity and help drivers to change careers.")
                    .pay(0, 15).odds(50, Desk, &[(Did("usa_retrain"), 12, "experience from earlier retraining")], &[For(Income, 18, 2000), People(Folk::Workers, 4)], &[For(Income, 12, 2000), Unrest(6), People(Folk::Workers, -8)]),
                choose("Require a driver in every cab", "Protect jobs at the expense of growth.")
                    .does(&[Mood(Of::Labour, 9), For(Income, -5, 1500)]),
            ]),
    ]),
    // ---- Brazil ------------------------------------------------------------------
    chain("bra_land", "Land Reform in Brazil", Nation("BRA"), &[], &[
        step("fence", "Landless Families", "tractor",
            "Four hundred landless families have occupied an unused ranch and set up camp. The owner lives in São Paulo and demands their removal. Similar occupations are taking place across the country.",
            &[
                choose("Buy and divide the land", "Compensate the owner and give the families legal titles.")
                    .pay(10, 18).does(&[Mood(Of::Farmers, 6), People(Folk::Precarious, 9), Mood(Of::Business, -6), Now(FoodCapacity, 3)]).mark("bra_plots").then("soy", 700, 1100),
                choose("Evict them by court order", "Enforce the law without violence, if the police can be controlled.")
                    .odds(50, Desk, &[(Happy(Of::Security, 60), -5, "the local police act on their own")], &[Mood(Of::Business, 6), Legit(1)], &[Legit(-7), Unrest(8), Now(Prestige, -5)]).then("soy", 600, 1000),
                choose("Send a mediator", "Calm the situation without settling who owns the land.")
                    .does(&[Unrest(-2), Mood(Of::Business, -2)]).then("soy", 600, 1000),
            ]),
        step("soy", "The Soya Boom", "grains",
            "Large farms in the interior are producing soya for export to China on a huge scale. Small farmers and settlements see few benefits. The government must decide where to invest.",
            &[
                choose("Build roads and ports", "Help the large farms to export more.")
                    .pay(5, 25).does(&[For(Income, 14, 2000), Mood(Of::Business, 8), Now(FoodCapacity, 5), With("CHN", 4)]).mark("bra_beans").then("table", 800, 1200),
                choose("Support small farms", "Provide credit to farmers who grow food for the home market.")
                    .pay(5, 14).does(&[Mood(Of::Farmers, 9), Now(FoodCapacity, 4), People(Folk::Farmers, 6)]).then("table", 800, 1200),
                choose("Negotiate in Congress", "Trade regional projects for votes and share out the investment.")
                    .only(VOTE).pay(20, 0).does(&[Now(LegislativeSupport, 6), Plant(Good::Grain, 1), Now(Administration, -1)]).then("table", 800, 1200),
                choose("Set production quotas", "Plan output from the capital, against the wishes of farmers.")
                    .only(CLOSED).does(&[Now(FoodCapacity, 5), Mood(Of::Farmers, -6), Loyal(3)]).then("table", 800, 1200),
                choose("Tax exports to fund schools", "Invest in education and accept protests from landowners.")
                    .does(&[Mood(Of::Business, -8), Science(50), Legit(3), Unrest(3)]).then("table", 800, 1200),
            ]),
        step("table", "Family Grants", "heart",
            "Poor families in the north-east receive a small monthly payment if their children attend school. It has reduced hunger and raised attendance. The government is considering how to continue the programme.",
            &[
                choose("Double the payment", "Reach more families at moderate cost.")
                    .pay(5, 15).does(&[People(Folk::Precarious, 12), Votes(12), Legit(5)]),
                choose("Link it to employment", "Require parents to look for work, which not all can find.")
                    .odds(55, Desk, &[(Did("bra_beans"), 8, "farms and ports are hiring"), (Did("bra_plots"), 6, "settlements need workers")], &[For(Income, 9, 1600), People(Folk::Precarious, 6)], &[People(Folk::Precarious, -7), Votes(-5)]),
                choose("Keep it unchanged", "Continue the programme at its present size.")
                    .does(&[Now(Approval, 1)]),
            ]),
    ]),
    chain("bra_forest", "The Amazon Forest", Nation("BRA"), &[Over(G::Course, 1)], &[
        step("smoke", "Deforestation in the Amazon", "fire",
            "Satellite images show that a very large area of the Amazon forest has been burned this year. Foreign governments express concern. Regional governors insist on the right to develop their land.",
            &[
                choose("Send forest rangers", "Enforce the law with thousands of new inspectors and helicopters.")
                    .pay(10, 15).does(&[With("DEU", 6), With("FRA", 5), Mood(Of::Business, -6), Mood(Of::Civic, 8), Now(Prestige, 3)]).mark("bra_rangers").then("offer", 700, 1100),
                choose("Recognise indigenous land", "Grant legal titles to the people who protect the forest.")
                    .pay(15, 3).does(&[People(Folk::Minorities, 10), Mood(Of::Civic, 7), Mood(Of::Farmers, -5)]).mark("bra_titles").then("offer", 700, 1100),
                choose("Allow development", "Support farmers and loggers, against foreign criticism.")
                    .does(&[Mood(Of::Business, 7), Now(FoodCapacity, 3), With("DEU", -7), With("FRA", -7), Now(Prestige, -3)]).then("offer", 700, 1100),
            ]),
        step("offer", "Foreign Money for the Forest", "coins",
            "Germany, France and Japan offer money to protect the forest. The foreign ministry wants to accept. The army fears that foreign governments will gain influence over the region.",
            &[
                choose("Accept on Brazilian terms", "Manage the money through a national bank and national inspectors.")
                    .pay(15, 0).odds(62, Abroad, &[(Did("bra_rangers"), 14, "deforestation has clearly slowed"), (Did("bra_titles"), 8, "indigenous communities support you")], &[Now(Cash, 25), With("DEU", 5), With("JPN", 4), Now(Prestige, 4)], &[Now(Prestige, -4)]).mark("bra_fund").then("road", 800, 1300),
                choose("Refuse the offer", "Defend national sovereignty, with the approval of the army.")
                    .does(&[Mood(Of::Security, 7), Votes(5), With("DEU", -5), With("FRA", -5)]).then("road", 800, 1300),
                choose("Ask for technology instead", "Request scientific cooperation on medicines from forest plants.")
                    .odds(45, Abroad, &[], &[Science(90), Plant(Good::Pharma, 1)], &[Now(Influence, -10)]).then("road", 800, 1300),
            ]),
        step("road", "A Road through the Forest", "path",
            "A governor wants to pave a road through the Amazon. It would give remote towns access to hospitals and markets. In the past, new roads have quickly led to illegal logging.",
            &[
                choose("Build it under protection", "Pave the road and set up checkpoints along its length.")
                    .pay(5, 15).odds(48, Desk, &[(Did("bra_rangers"), 18, "rangers know the area")], &[For(Income, 10, 1600), Now(Approval, 3)], &[With("DEU", -6), With("FRA", -6), Mood(Of::Civic, -9)]),
                choose("Use hospital boats instead", "Improve medical care along the rivers without a road.")
                    .pay(0, 5).does(&[Mood(Of::Civic, 6), People(Folk::Minorities, 5)]),
                choose("Reject the road", "Protect the forest and accept the governor's criticism.")
                    .does(&[Mood(Of::Business, -4), With("DEU", 2)]),
            ]).echo(&[(Did("bra_fund"), "The donor countries have asked for a report on the new road.")]),
    ]),
    chain("bra_rain", "Drought and Energy", Nation("BRA"), &[], &[
        step("level", "Low Water in the Reservoirs", "waves",
            "Hydroelectric dams supply about nine tenths of Brazil's electricity. After months without enough rain, the reservoirs are very low. Engineers warn of widespread power cuts.",
            &[
                choose("Ration electricity now", "Require everyone to use a fifth less power.")
                    .does(&[Now(Approval, -3), For(Income, -10, 240), Legit(3), Now(EnergyCapacity, 3)]).mark("bra_rationed").then("turbines", 500, 800),
                choose("Wait for rain", "Avoid unpopular measures and accept the risk of a severe shortage.")
                    .odds(45, Luck, &[], &[Now(Approval, 2)], &[Now(EnergyCapacity, -8), Now(Approval, -6), For(Income, -14, 300)]).then("turbines", 500, 800),
                choose("Reward towns that save power", "Hold a national competition to reduce consumption.")
                    .only(VOTE).pay(3, 2).odds(62, Home, &[], &[Now(EnergyCapacity, 7), Votes(6), Mood(Of::Civic, 5)], &[Now(EnergyCapacity, 1), Now(Approval, -2)]).then("turbines", 500, 800),
                choose("Cut power district by district", "Keep government areas supplied and hide the timetable from the public.")
                    .only(CLOSED).does(&[Now(EnergyCapacity, 5), Legit(-5), Loyal(2), Unrest(4)]).then("turbines", 500, 800),
                choose("Rent floating power stations", "A quick and expensive source of electricity.")
                    .pay(0, 16).does(&[Now(EnergyCapacity, 2)]).then("turbines", 500, 800),
            ]),
        step("turbines", "New Sources of Energy", "lightning",
            "The rains have returned, and the crisis is over for now. Energy planners want to use the moment to reduce dependence on hydropower. Public interest will soon fade.",
            &[
                choose("Build gas power stations", "Import gas from Bolivia as a reserve for dry years.")
                    .pay(5, 15).does(&[Now(EnergyCapacity, 7), Land("BOL", 6, 3)]).then("dam", 900, 1300),
                choose("Invest in cane, wind and sun", "Develop renewable energy in the north-east.")
                    .pay(10, 18).does(&[Now(EnergyCapacity, 7), Mood(Of::Farmers, 6), Mood(Of::Civic, 5), Plant(Good::Chemicals, 1)]).mark("bra_cane").then("dam", 900, 1300),
                choose("Connect north and south", "Move electricity between regions with different rainfall.")
                    .pay(5, 12).odds(65, Desk, &[(Did("bra_rationed"), 8, "lessons from power rationing")], &[Now(EnergyCapacity, 8), Now(Administration, 1)], &[Now(EnergyCapacity, 2)]).then("dam", 900, 1300),
                choose("Take no further action", "Save money until the next drought.")
                    .does(&[Now(Approval, 1), Now(EnergyCapacity, -4)]).then("dam", 800, 1200),
            ]),
        step("dam", "A Giant Dam in the Amazon", "buildings",
            "Engineers propose one of the world's largest dams on an Amazon river. It would supply millions of homes. Indigenous villages would be flooded, and their leaders have won international support.",
            &[
                choose("Build the full dam", "Gain a great deal of power at the expense of the local communities.")
                    .pay(20, 35).does(&[Now(EnergyCapacity, 14), Mood(Of::Business, 7), People(Folk::Minorities, -12), Now(Prestige, -4)]),
                choose("Build a smaller dam by consent", "Flood less land and negotiate with the residents.")
                    .pay(25, 22).odds(52, Home, &[(Did("bra_titles"), 15, "communities trust their land titles")], &[Now(EnergyCapacity, 9), Legit(5), Now(Prestige, 4)], &[Legit(-3), Mood(Of::Business, -4)]),
                choose("Protect the river", "Give up the project and look for energy elsewhere.")
                    .does(&[People(Folk::Minorities, 6), Mood(Of::Civic, 6), Mood(Of::Business, -5)]),
            ]).echo(&[(Did("bra_cane"), "Wind farms in the north-east have reduced the need for new dams.")]),
    ]).driven(&[(Under(G::Energy, 112), 8)]),
    chain("bra_creditors", "Foreign Debt", Nation("BRA"), &[Under(G::Course, 12)], &[
        step("hotel", "Talks with the Monetary Fund", "bank",
            "Inspectors from the International Monetary Fund have arrived in Brasília. In return for loans, they expect a budget surplus. Protesters outside their hotel demand an end to spending cuts.",
            &[
                choose("Meet every payment on time", "Gain the trust of investors at the cost of public spending.")
                    .does(&[For(Income, -8, 720), Mood(Of::Business, 7), Mood(Of::Labour, -5), With("USA", 5)]).mark("bra_paid").then("rating", 600, 1000),
                choose("Renegotiate the terms", "Ask for lower interest rates and more time.")
                    .pay(20, 0).odds(50, Abroad, &[(Under(G::Debt, 60), 10, "public finances are sound")], &[Now(Cash, 20), Legit(3)], &[Mood(Of::Business, -8), For(Income, -8, 540)]).then("rating", 600, 1000),
                choose("End cooperation with the Fund", "Voters approve, and investors withdraw their money.")
                    .does(&[Votes(8), Mood(Of::Labour, 7), Mood(Of::Business, -12), With("USA", -8), For(Income, -12, 540)]).mark("bra_defied").then("rating", 600, 1000),
            ]),
        step("rating", "The Credit Rating", "chart",
            "A rating agency in New York will soon publish its assessment of Brazil's debt. A better grade would lower interest costs. Its analysts have asked for a meeting with the government.",
            &[
                choose("Present the full accounts", "Show both the strengths and the weaknesses of the budget.")
                    .odds(58, Desk, &[(Did("bra_paid"), 15, "a perfect payment record"), (Did("bra_defied"), -20, "the earlier break with the Fund")], &[For(Income, 12, 1400), Now(Prestige, 4), Mood(Of::Business, 6)], &[For(Income, -6, 700), Now(Prestige, -2)]),
                choose("Build currency reserves", "Become less dependent on the opinion of foreign lenders.")
                    .pay(5, 20).does(&[Now(Prestige, 4), Legit(4), For(Income, 5, 1500)]),
                choose("Offer a friendly reception", "Hope that a good impression outweighs the figures.")
                    .odds(30, Luck, &[], &[For(Income, 8, 1200)], &[Now(Prestige, -2)]),
            ]),
    ]),
    chain("bra_favela", "The Favelas of Rio", Nation("BRA"), &[Over(G::Course, 9)], &[
        step("stairs", "Life without the State", "buildings",
            "About a hundred thousand people live in a hillside settlement above Rio de Janeiro. Criminal gangs control electricity, gas and security there. Residents rarely see the state except during police raids.",
            &[
                choose("Establish a lasting presence", "Open a police post, a clinic and public transport.")
                    .pay(10, 20).odds(55, Desk, &[(Over(G::Approval, 55), 5, "broad public support")], &[Legit(7), Unrest(-7), People(Folk::Precarious, 7)], &[Unrest(6), Legit(-4)]).mark("bra_hill").then("game", 800, 1200),
                choose("Grant property titles", "Give residents a legal address and access to credit.")
                    .pay(15, 3).does(&[People(Folk::Precarious, 9), For(Income, 5, 1600), Mood(Of::Business, -2)]).mark("bra_deeds").then("game", 800, 1200),
                choose("Increase police raids", "Popular elsewhere in the city, but dangerous for residents.")
                    .does(&[Mood(Of::Security, 6), Votes(4), People(Folk::Precarious, -9), Infamy(1)]).then("game", 800, 1200),
            ]),
        step("game", "Hosting the World Cup", "trophy",
            "Brazil has been offered the football World Cup. Many people are enthusiastic, while others ask for hospitals and schools instead of stadiums. The cost would be very high.",
            &[
                choose("Host it in twelve cities", "Build stadiums across the country at great expense.")
                    .pay(15, 35).odds(55, Desk, &[(Did("bra_hill"), 12, "the hillside districts are calm")], &[Now(Prestige, 12), Now(Approval, 4), For(Income, 8, 900)], &[Unrest(12), Now(Approval, -5), Now(Prestige, 3)]),
                choose("Host it in six cities", "Limit the cost and publish all contracts.")
                    .pay(15, 15).does(&[Now(Prestige, 6), Legit(4)]),
                choose("Build hospitals instead", "Decline the tournament and invest in health care.")
                    .does(&[Now(Approval, -3), Legit(5), Mood(Of::Professionals, 7), People(Folk::Precarious, 4)]),
            ]).echo(&[(Did("bra_deeds"), "Residents with new property titles ask to share in the benefits of the tournament.")]),
    ]),
    // ---- Cuba --------------------------------------------------------------------
    chain("cub_two", "Cuba's Two Currencies", Nation("CUB"), &[], &[
        step("doctor", "Doctors Leave Their Posts", "coins",
            "State salaries are paid in pesos, while tourism workers earn dollars. A surgeon can earn more as a taxi driver than in a hospital. Many doctors and teachers are leaving their professions.",
            &[
                choose("Raise doctors' salaries", "Keep specialists in the hospitals at a cost to the budget.")
                    .pay(5, 20).does(&[Mood(Of::Professionals, 9), Legit(3)]).mark("cub_doctors").then("table", 700, 1100),
                choose("Allow small businesses", "License restaurants and shops within strict limits.")
                    .pay(15, 0).does(&[For(Income, 10, 1500), Mood(Of::Faith, 2), Mood(Of::CivilService, -7), People(Folk::Precarious, 5)]).mark("cub_shops").then("table", 700, 1100),
                choose("Appeal to their sense of duty", "Ask professionals to stay without better pay.")
                    .does(&[Mood(Of::Professionals, -5), Loyal(2)]).then("table", 600, 1000),
            ]),
        step("table", "Private Restaurants Expand", "scales",
            "A private restaurant in Havana has far more seats than its licence allows. It pays taxes and serves many officials. The party must decide whether private business may grow.",
            &[
                choose("Let private firms grow", "Accept inequality in return for growth.")
                    .does(&[For(Income, 12, 1500), Loyal(-5), Legit(3), Mood(Of::Business, 8)]).mark("cub_open").then("one", 800, 1300),
                choose("Enforce the limits", "Protect socialist principles at the expense of the economy.")
                    .does(&[For(Income, -6, 700), Loyal(5), Mood(Of::Business, -8)]).then("one", 800, 1300),
                choose("Convert them to cooperatives", "Let employees share ownership and decisions.")
                    .pay(10, 3).odds(55, Desk, &[(Did("cub_shops"), 8, "a licensing system already exists")], &[For(Income, 8, 1500), Mood(Of::Labour, 6), Loyal(3)], &[For(Income, -4, 600)]).then("one", 800, 1300),
            ]),
        step("one", "A Single Currency", "bank",
            "Two kinds of peso are in use, one for local goods and one linked to the dollar. Economists want to merge them because the system distorts prices and wages. A sudden change could wipe out savings.",
            &[
                choose("Merge them in one day", "End the double system quickly, at the risk of inflation.")
                    .pay(20, 10).odds(46, Desk, &[(Did("cub_open"), 14, "enough goods in the shops")], &[For(Income, 18, 2000), Legit(6), Now(Administration, 2)], &[Now(Approval, -6), Unrest(8), People(Folk::Pensioners, -6)]),
                choose("Merge them step by step", "Spread the change over several years.")
                    .pay(10, 5).does(&[For(Income, 8, 1800), Now(Administration, 1)]),
                choose("Let the public vote on a plan", "Present three proposals and accept the result.")
                    .only(VOTE).pay(10, 0).does(&[Legit(6), Votes(5), For(Income, 8, 1200)]),
                choose("Consult every workplace", "Hold a year of public discussion within the party's limits.")
                    .only(CLOSED).pay(5, 2).odds(62, Home, &[], &[Legit(8), Loyal(4), For(Income, 9, 1500)], &[Loyal(-5), Legit(2)]),
                choose("Postpone the reform", "Avoid the risk and keep the present system.")
                    .does(&[Legit(-3), Mood(Of::Professionals, -4)]),
            ]).echo(&[(Did("cub_doctors"), "Several doctors have returned to the hospitals since the pay rise.")]),
    ]),
    chain("cub_sugar", "The End of the Sugar Age", Nation("CUB"), &[], &[
        step("mill", "The Old Sugar Mills", "grains",
            "Sugar shaped the Cuban economy for centuries. The Soviet Union once bought the harvest at a high price, but that market is gone. Many mills are old and work at a loss.",
            &[
                choose("Close half and retrain workers", "Continue to pay wages while the cane cutters attend school.")
                    .pay(10, 18).does(&[Mood(Of::Labour, 4), Science(40), Now(FoodCapacity, 3), Loyal(3)]).mark("cub_school").then("fields", 700, 1100),
                choose("Attempt a record harvest", "Mobilise soldiers and students to increase production.")
                    .odds(38, Luck, &[(Dear(Good::Grain, 110), 10, "high world prices")], &[Now(Cash, 30), Now(Prestige, 3)], &[For(Income, -12, 500), Mood(Of::Labour, -5)]).then("fields", 600, 1000),
                choose("Invite Brazilian investors", "Modernise the mills with foreign partners.")
                    .pay(10, 0).does(&[For(Income, 10, 1500), With("BRA", 6), Mood(Of::CivilService, -4)]).mark("cub_partners").then("fields", 700, 1100),
            ]),
        step("fields", "Unused Farmland", "tractor",
            "Thorn bushes now cover much of the abandoned sugar land. At the same time, Cuba imports most of its food. Farmers and experts call for new forms of land use.",
            &[
                choose("Give land to new farmers", "Offer ten hectares to anyone who will clear and farm it.")
                    .pay(10, 0).odds(62, Home, &[(Did("cub_shops"), 8, "earlier licences were respected")], &[Now(FoodCapacity, 9), Mood(Of::Farmers, 10)], &[Now(FoodCapacity, 2), Mood(Of::Farmers, -4)]).mark("cub_plots").then("rum", 800, 1200),
                choose("Support urban gardens", "Grow vegetables on unused land in the cities.")
                    .pay(5, 3).does(&[Now(FoodCapacity, 5), Mood(Of::Civic, 5)]).then("rum", 800, 1200),
                choose("Continue to import food", "Buy from abroad for cash, even from American suppliers.")
                    .pay(0, 8).does(&[Now(Approval, 1), With("USA", 2)]).then("rum", 800, 1200),
                choose("Send office workers to the fields", "Mobilise state employees with modest results.")
                    .does(&[Now(FoodCapacity, 2), People(Folk::StateEmployees, -5), Now(Administration, -1)]).then("rum", 800, 1200),
            ]),
        step("rum", "New Exports for Cuba", "package",
            "Cuba needs new sources of income in place of sugar. It has well-known rum and cigars, attractive beaches and many trained doctors. The government must decide what to develop first.",
            &[
                choose("Exchange doctors for oil", "Send medical staff to Venezuela and other partners.")
                    .pay(10, 0).does(&[Now(EnergyCapacity, 8), Land("VEN", 10, 5), Mood(Of::Professionals, -6), Now(Prestige, 4)]),
                choose("Build hotels on the coast", "Expand tourism together with foreign companies.")
                    .pay(5, 15).odds(60, Desk, &[(Did("cub_partners"), 8, "foreign partners were paid on time")], &[For(Income, 24, 1800), With("FRA", 4)], &[For(Income, 6, 900), Mood(Of::Civic, -5)]),
                choose("Develop medicines", "Invest in Cuban laboratories that produce vaccines.")
                    .pay(5, 10).does(&[Plant(Good::Pharma, 1), Science(60), Now(Prestige, 3)]),
                choose("Keep full state control", "Protect the socialist economy and accept slow growth.")
                    .does(&[Loyal(4), For(Income, 4, 900)]),
            ]).echo(&[(Did("cub_plots"), "Food markets offer more local produce than before.")]),
    ]),
    chain("cub_strait", "Cuba and the United States", Nation("CUB"), &[Over(G::Course, 1)], &[
        step("raft", "Leaving by Sea", "boat",
            "Six people have tried to reach Florida on a home-made raft and were stopped by the American coast guard. Many others are planning the same journey. The government must decide how to respond to emigration.",
            &[
                choose("Let people leave freely", "Open a port, which relieves pressure at home and angers Washington.")
                    .does(&[Unrest(-6), With("USA", -8), People(Folk::Students, -5), Legit(-2)]).mark("cub_port").then("letter", 600, 1000),
                choose("Negotiate legal emigration", "Agree on a fixed number of visas each year.")
                    .pay(20, 0).odds(52, Abroad, &[(Dislikes("USA", 60), -10, "contacts with Washington are poor")], &[With("USA", 9), Legit(4), Unrest(-3)], &[Now(Prestige, -2)]).mark("cub_visas").then("letter", 700, 1100),
                choose("Ask people why they leave", "Hold public meetings and respond to complaints.")
                    .only(VOTE).pay(5, 5).does(&[Legit(5), Votes(5), People(Folk::Students, 5)]).then("letter", 600, 1000),
                choose("Increase local surveillance", "Let neighbourhood committees question families with plans to leave.")
                    .only(CLOSED).does(&[Loyal(5), Mood(Of::Civic, -5), Legit(-2)]).then("letter", 600, 1000),
                choose("Hold patriotic rallies", "Blame Washington and call for unity.")
                    .does(&[Loyal(5), Now(Approval, 1), With("USA", -4), Mood(Of::Civic, -4)]).then("letter", 600, 1000),
            ]),
        step("letter", "Trade despite the Embargo", "envelope",
            "American farmers want to sell maize to Cuba and have support from senators in farm states. Cuban exiles in Florida oppose any trade. The embargo has been in force for about forty years.",
            &[
                choose("Buy American maize", "Pay in cash and open a first channel for trade.")
                    .pay(5, 10).does(&[With("USA", 8), Now(FoodCapacity, 3), Trust("USA", 5)]).mark("cub_maize").then("flag", 900, 1400),
                choose("Exchange prisoners first", "Begin with a humanitarian gesture on both sides.")
                    .pay(25, 0).odds(50, Abroad, &[(Did("cub_visas"), 12, "visa talks built contacts")], &[With("USA", 14), Now(Prestige, 4), Mood(Of::Civic, 7)], &[With("USA", -5), Loyal(-3)]).then("flag", 900, 1400),
                choose("Refuse trade under the embargo", "Demand that Washington first end its restrictions.")
                    .does(&[Loyal(6), Mood(Of::Security, 4), With("USA", -4)]).then("flag", 800, 1300),
            ]),
        step("flag", "Restoring Diplomatic Ties", "flag",
            "A private envoy from Washington says that the United States is ready to discuss full relations and an end to the embargo. He asks for a gesture in return. Veterans of the revolution are suspicious.",
            &[
                choose("Restore full relations", "Open embassies and trade, against the wishes of the old guard.")
                    .pay(25, 0).odds(45, Abroad, &[(Did("cub_maize"), 12, "support from American farm states"), (Likes("USA", 0), 12, "better relations with Washington")], &[Relief("USA"), With("USA", 25), For(Income, 25, 1500), Now(Prestige, 8), Loyal(-6)], &[With("USA", -5), Loyal(-4), Now(Prestige, -3)]),
                choose("Agree only on business", "Allow flights and telephone links without political concessions.")
                    .pay(10, 0).does(&[With("USA", 10), For(Income, 12, 1200)]),
                choose("Decline politely", "Keep contacts friendly and change nothing.")
                    .does(&[Loyal(4), With("USA", 2)]),
            ]).echo(&[(Did("cub_port"), "Many Cubans in Florida arrived during the summer when the port was open.")]),
    ]),
    chain("cub_after", "A New Generation in Cuba", Nation("CUB"), &[Over(G::Course, 8)], &[
        step("beards", "The Ageing Leadership", "hourglass",
            "Most leaders of the revolution are now old, while seven in ten Cubans were born after 1959. Young people feel little connection with the party. Officials ask who will lead the country in the future.",
            &[
                choose("Promote younger leaders", "Bring engineers and regional officials into the government.")
                    .pay(20, 0).does(&[Heir(18), Loyal(-6), Legit(5), Votes(4), People(Folk::Students, 6)]).mark("cub_young").then("net", 700, 1100),
                choose("Introduce term limits", "Limit every senior post to ten years.")
                    .pay(25, 0).does(&[Legit(8), Heir(10), Loyal(-8)]).then("net", 700, 1100),
                choose("Keep the veterans in office", "Rely on experience and loyalty at the expense of the young.")
                    .does(&[Loyal(6), Heir(-8), People(Folk::Students, -6)]).then("net", 700, 1100),
            ]),
        step("net", "Foreign Media on Hard Disks", "cpu",
            "Films, news and price lists from abroad circulate every week on hard disks. They reach more people than the state newspapers. The party must decide how to respond.",
            &[
                choose("Offer public internet access", "Open connections in parks and squares, with less control over information.")
                    .pay(5, 12).does(&[People(Folk::Students, 9), Mood(Of::Civic, 8), Loyal(-4), Science(40)]),
                choose("Add domestic programmes", "Compete with better Cuban series and films.")
                    .pay(10, 2).odds(58, Home, &[(Did("cub_young"), 10, "younger leaders know the audience")], &[Now(Approval, 4), Now(Prestige, 3)], &[Now(Approval, -1)]),
                choose("Confiscate the disks", "Enforce the ban, although new copies will appear.")
                    .does(&[Loyal(4), People(Folk::Students, -8), Mood(Of::Security, 3)]),
            ]),
    ]),
];
