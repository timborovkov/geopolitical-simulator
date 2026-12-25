//! World stories: the governments they concern get the same news within a few weeks and
//! answer it in their own way; the others only read about it. A story of this kind begins when the simulated world gives it a
//! cause, at most one every eighteen months. A new illness and a natural disaster need none. All of it is authored fiction; the crash, the virus, the
//! wave and the summit are none of the real ones of the years after January 2000.
//!
//! Causes and drives here may only look at the world (prices, tension, disputes),
//! because one story begins for everybody at once.
use super::prelude::*;

/// Whom a world story concerns besides the region where it happens: at least one of the
/// facts must hold. A story that is not listed concerns everybody.
pub(super) static CONCERNS: &[(&str, &[super::If])] = &[
    // Countries that sell much oil gain from a high price.
    ("world_oil", &[No(&Makes(Good::Oil, 3))]),
    // An illness arrives with the travellers.
    (
        "world_fever",
        &[Over(G::Wealth, 4_000), Over(G::People, 60)],
    ),
    (
        "world_boom",
        &[Over(G::Wealth, 5_000), Makes(Good::Electronics, 3)],
    ),
    // Donors are asked for help, and so are the neighbours.
    (
        "world_wave",
        &[Over(G::Wealth, 9_000), Over(G::Prestige, 45)],
    ),
    ("world_exodus", &[Over(G::Wealth, 12_000)]),
    (
        "world_climate",
        &[Over(G::Wealth, 9_000), Over(G::People, 60)],
    ),
    (
        "world_bread",
        &[
            Under(G::Wealth, 4_000),
            Under(G::Food, 95),
            Makes(Good::Grain, 5),
        ],
    ),
];

pub(super) static CHAINS: &[Chain] = &[
    chain("world_crash", "Global Financial Freeze", World, &[], &[
        step("bank", "Interbank Credit Freezes", "bank",
            "A major international bank has collapsed overnight, triggering an immediate freeze in interbank lending. Equity markets are plunging, corporate credit lines are seizing up, and your central bank governor warns that domestic institutions face a liquidity run within days.",
            &[
                choose("Guarantee all deposits", "Issue a blanket sovereign backstop to halt panic, staking the state's balance sheet on market confidence.")
                    .pay(5, 0).odds(63, Home, &[(Under(G::Debt, 50), 10, "low public debt"), (Over(G::Debt, 90), -15, "high public debt")], &[Legit(6), Now(Approval, 2)], &[Now(Cash, -30), Legit(-5), For(Income, -12, 600)]).mark("world_guarantee").then("queue", 150, 300),
                choose("Recapitalise banks for equity", "Inject emergency treasury funds in exchange for controlling public stakes in major lenders.")
                    .pay(10, 30).does(&[For(Income, 10, 1500), Mood(Of::Business, 5), Mood(Of::Labour, -5), Now(Approval, -2)]).mark("world_shares").then("queue", 150, 300),
                choose("Allow insolvent lenders to fail", "Refuse bailouts and let market discipline clear distressed institutions, risking a sharp credit contraction.")
                    .does(&[For(Income, -20, 720), Mood(Of::Business, -9), People(Folk::Clerks, -6), Legit(1)]).then("queue", 150, 300),
            ]),
        step("queue", "Recession Hits the Workforce", "people",
            "The financial shock has spread into the real economy. Export orders are falling, factories are cutting shifts, and unemployment claims are rising sharply across industrial and commercial districts.",
            &[
                choose("Launch fiscal stimulus", "Fund infrastructure, public works, and short-time wage support through deficit spending.")
                    .pay(0, 35).does(&[For(Income, 16, 1200), People(Folk::Workers, 7), Mood(Of::Labour, 6), Plant(Good::Machinery, 1)]).mark("world_spent").then("blame", 500, 800),
                choose("Enforce austerity", "Cut discretionary spending to defend fiscal solvency and reassure sovereign bondholders.")
                    .does(&[Now(Cash, 12), For(Income, -10, 900), Unrest(6), People(Folk::Workers, -6)]).then("blame", 500, 800),
                choose("Raise protective tariffs", "Shield domestic manufacturers from foreign competition at the risk of retaliatory trade friction.")
                    .does(&[With("all", -3), Mood(Of::Labour, 5), Mood(Of::Farmers, 4), For(Income, -5, 900)]).then("blame", 500, 800),
            ]),
        step("blame", "Post-Crisis Reckoning", "scales",
            "Markets have stabilised, but public anger over regulatory failures remains intense. Parliamentary committees and independent economists are pressing for structural reform of the financial sector.",
            &[
                choose("Enact strict financial oversight", "Impose higher capital requirements and empower an independent regulatory commission.")
                    .pay(20, 0).does(&[Legit(7), Mood(Of::Business, -6), Now(Administration, 2), For(Income, 5, 2000)]),
                choose("Levy a banking windfall tax", "Recover public rescue costs through a dedicated surcharge on financial-sector profits.")
                    .odds(57, Abroad, &[(Did("world_shares"), 15, "state seats on bank boards")], &[Now(Cash, 25), Legit(4)], &[Mood(Of::Business, -9), For(Income, -5, 900)]),
                choose("Focus on recovery without new rules", "Keep regulations light to avoid slowing private lending and business investment.")
                    .does(&[Mood(Of::Business, 5), Legit(-4)]),
            ]).echo(&[(Did("world_guarantee"), "Your blanket deposit guarantee held without requiring a full payout."), (Did("world_spent"), "Counter-cyclical stimulus projects remain visible across the transport network.")]),
    ]).again(10).shakes(Shock::CreditSqueeze, 20),
    chain("world_oil", "Global Energy Shock", World, &[Either(&[Dear(Good::Oil, 104), Hot(At::Gulf, 45), Over(G::Tension, 35)])], &[
        step("price", "Crude Prices Spike", "drop",
            "Benchmark oil prices have surged by a third in a matter of weeks. Freight costs are climbing, airlines are cutting routes, and energy ministries worldwide are reviewing strategic stockpiles.",
            &[
                choose("Release strategic reserves", "Draw down national petroleum stockpiles to cool domestic fuel prices and calm markets.")
                    .odds(62, Desk, &[(Makes(Good::Oil, 15), 12, "domestic oil production")], &[Now(Approval, 3), Legit(2)], &[Now(EnergyCapacity, -4)]).then("habit", 250, 450),
                choose("Subsidise fuel at the pump", "Absorb the price spike through the treasury to shield motorists and logistics operators.")
                    .pay(0, 22).does(&[Now(Approval, 4), People(Folk::Workers, 4)]).then("habit", 250, 450),
                choose("Target relief to low-income households", "Let market prices encourage conservation while issuing direct energy rebates to vulnerable families.")
                    .pay(0, 8).does(&[Now(EnergyCapacity, 4), People(Folk::Precarious, 4), Now(Approval, -2)]).mark("world_thrift").then("habit", 250, 450),
                choose("Condemn market speculation", "Avoid fiscal intervention and pressure international regulators to curb commodity speculation.")
                    .does(&[Now(Approval, -1)]).then("habit", 250, 450),
            ]),
        step("habit", "Energy Policy Crossroads", "path",
            "Months of volatile fuel costs have forced a strategic debate over national energy security. Ministries have prepared competing long-term plans to reduce vulnerability to future supply shocks.",
            &[
                choose("Accelerate energy transition", "Invest heavily in electrified rail, grid efficiency, and non-fossil power generation.")
                    .pay(5, 28).does(&[Now(EnergyCapacity, 10), Mood(Of::Civic, 7), Science(40)]),
                choose("Lock in long-term supply contracts", "Negotiate multi-decade bilateral supply agreements with major exporting nations.")
                    .pay(20, 0).odds(60, Abroad, &[], &[Now(EnergyCapacity, 6), With("SAU", 5), With("RUS", 3)], &[Now(Prestige, -2)]),
                choose("Expand domestic extraction", "Open new offshore and frontier exploration blocks despite environmental opposition.")
                    .pay(5, 14).does(&[Plant(Good::Oil, 1), Plant(Good::Gas, 1), Mood(Of::Civic, -7)]),
                choose("Maintain current policy", "Allow energy markets to normalise without committing new public capital.")
                    .does(&[Now(Approval, 1), Now(EnergyCapacity, -2)]),
            ]).echo(&[(Did("world_thrift"), "Higher fuel prices have already driven measurable conservation across transport and industry.")]),
    ]).again(9).shakes(Shock::OilSqueeze, 30).driven(&[(Hot(At::Gulf, 50), 12), (Dear(Good::Oil, 112), 10), (Over(G::Tension, 35), 5)]),
    chain("world_fever", "Novel Outbreak", World, &[], &[
        step("ward", "Unidentified Pathogen Reported", "medic",
            "Health authorities in {place} report clusters of a severe, previously unknown respiratory illness. International air travel continues unabated, and epidemiologists warn that early containment windows are closing rapidly.",
            &[
                choose("Impose immediate border controls", "Restrict international arrivals and mandate quarantine screening despite heavy economic disruption.")
                    .does(&[For(Income, -16, 240), With("all", -1), Legit(3)]).mark("world_closed").then("spread", 60, 130),
                choose("Deploy international medical teams", "Send specialists, testing kits, and aid to help contain the outbreak at its source.")
                    .pay(5, 10).odds(58, Abroad, &[], &[Now(Prestige, 7), With("all", 2), Science(40)], &[Mood(Of::Professionals, -5), Now(Prestige, 2)]).mark("world_helped").then("spread", 60, 130),
                choose("Expand domestic testing and daily briefings", "Stand up fever clinics nationwide and publish transparent daily epidemiological data.")
                    .pay(0, 14).does(&[Legit(5), Mood(Of::Professionals, 6)]).mark("world_honest").then("spread", 60, 130),
                choose("Downplay the threat", "Avoid alarming markets or restricting movement until domestic transmission is confirmed.")
                    .does(&[Legit(-3), Now(Approval, 1)]).then("spread", 60, 130),
            ]),
        step("spread", "Community Transmission", "house",
            "The pathogen has reached major urban centres. Hospital wards are nearing capacity, commercial activity is slowing, and cabinet ministers are divided between aggressive containment and keeping the economy open.",
            &[
                choose("Enforce a six-week lockdown", "Close non-essential venues and restrict movement to break transmission chains.")
                    .odds(66, Home, &[(Did("world_honest"), 12, "high public trust in briefings"), (Did("world_closed"), 5, "slower initial seeding")], &[Legit(6), For(Income, -18, 180), Now(Approval, 2)], &[Unrest(9), For(Income, -22, 260), Now(Approval, -4)]).then("jab", 250, 420),
                choose("Shield vulnerable groups only", "Focus restrictions on care homes and high-risk citizens while keeping commerce open.")
                    .odds(47, Desk, &[(Did("world_honest"), 10, "strong contact tracing")], &[For(Income, -7, 200), Legit(4)], &[People(Folk::Pensioners, -10), Legit(-7), Now(Approval, -4)]).then("jab", 250, 420),
                choose("Rely on voluntary precautions", "Issue public guidance without legally binding closures or mandates.")
                    .does(&[For(Income, -8, 260), Legit(-5), People(Folk::Pensioners, -7), Mood(Of::Professionals, -8)]).then("jab", 250, 420),
            ]),
        step("jab", "Vaccine Allocation", "flask",
            "An effective vaccine has cleared clinical trials, but initial production falls far short of global demand. Diplomatic delegations from lower-income nations are requesting early supply commitments.",
            &[
                choose("Commit to global dose sharing", "Dedicate a fixed share of initial deliveries to international health pools.")
                    .pay(10, 5).does(&[Now(Prestige, 9), With("all", 3), Region("africa", 3), Region("south_asia", 2), Votes(-4)]),
                choose("Prioritise domestic coverage first", "Complete national immunisation before authorising international exports.")
                    .does(&[Now(Approval, 3), With("all", -1), For(PublicMood, 2, 400)]),
                choose("Build regional manufacturing capacity", "Fund new domestic pharmaceutical plants to expand global supply for future outbreaks.")
                    .pay(5, 20).does(&[Plant(Good::Pharma, 2), Science(70), Now(Prestige, 4)]),
            ]).echo(&[(Did("world_helped"), "Your early medical deployment earned lasting diplomatic goodwill across the affected region.")]),
    ]).again(12).shakes(Shock::HealthScare, 25),
    chain("world_boom", "Global Technology Boom", World, &[Under(G::Tension, 60)], &[
        step("garage", "Breakthrough Consumer Tech", "cpu",
            "A new wave of personal computing hardware and software has triggered explosive global demand. Venture capital is flooding into electronics hubs, and manufacturers are scrambling to secure skilled labour and supply chains.",
            &[
                choose("Subsidise domestic assembly", "Offer tax incentives, power infrastructure, and expedited permits to capture manufacturing.")
                    .pay(10, 18).odds(57, Desk, &[(Makes(Good::Electronics, 8), 12, "existing electronics base")], &[Plant(Good::Electronics, 2), For(Income, 10, 1500)], &[Now(Cash, -5), Mood(Of::Business, -3)]).mark("world_factory").then("bubble", 500, 900),
                choose("Invest in STEM education", "Expand technical curricula and university engineering grants to build long-term talent.")
                    .pay(5, 14).does(&[Science(90), People(Folk::Students, 7)]).then("bubble", 500, 900),
                choose("Tax the windfall", "Introduce a targeted digital and hardware levy to capture fiscal revenue from the surge.")
                    .does(&[Now(Cash, 14), Mood(Of::Business, -5), Plant(Good::Electronics, -1)]).then("bubble", 500, 900),
                choose("Stay hands-off", "Let private markets allocate capital without state subsidies or new levies.")
                    .does(&[Mood(Of::Professionals, -3)]).then("bubble", 500, 900),
            ]),
        step("bubble", "Speculative Overheating", "chart",
            "Tech valuations have decoupled from underlying earnings. Retail investors are borrowing heavily to buy unproven start-ups, and your central bank warns of a sharp correction.",
            &[
                choose("Tighten credit and margin rules", "Cool speculative excess early, accepting short-term backlash from investors.")
                    .pay(20, 0).odds(58, Desk, &[], &[Legit(4), For(Income, 8, 1500), Now(Administration, 1)], &[Mood(Of::Business, -7), For(Income, -6, 500)]),
                choose("Let the expansion run", "Avoid interrupting growth and hope underlying productivity justifies valuations.")
                    .odds(45, Luck, &[(Did("world_factory"), 12, "strong domestic manufacturing fundamentals")], &[Now(Cash, 30), Now(Approval, 3)], &[For(Income, -16, 700), Mood(Of::Business, -8), Now(Approval, -3)]),
                choose("Channel tax receipts into public R&D", "Convert boom-era revenue into permanent laboratory endowments before markets cool.")
                    .pay(0, 10).does(&[Science(110), Mood(Of::Professionals, 6)]),
                choose("Issue a formal risk warning", "Caution investors publicly without altering monetary or regulatory policy.")
                    .does(&[Legit(1), Now(Approval, -1)]),
            ]),
    ]).again(10).shakes(Shock::TechBoom, 25),
    chain("world_wave", "Catastrophic Natural Disaster", World, &[], &[
        step("night", "Emergency Reports from {place}", "waves",
            "A major seismic and coastal disaster has struck {place}, flattening towns and severing power and transport links. Local authorities have issued an urgent appeal for international search-and-rescue and humanitarian aid.",
            &[
                choose("Dispatch immediate airlift relief", "Deploy emergency shelters, clean water, and rescue teams within hours.")
                    .pay(5, 10).does(&[Now(Prestige, 6), With("all", 2), Legit(3)]).mark("world_first").then("rubble", 200, 400),
                choose("Match public charitable donations", "Double citizen contributions through the treasury to mobilise broad civil support.")
                    .pay(0, 7).odds(70, Home, &[], &[Now(Approval, 4), Now(Prestige, 4), Mood(Of::Civic, 7)], &[Now(Prestige, 1)]).then("rubble", 200, 400),
                choose("Deploy naval hospital and logistics vessels", "Use military sealift to deliver heavy medical and engineering capacity.")
                    .odds(60, Force, &[], &[Now(Prestige, 7), With("all", 1), Mood(Of::Security, 5)], &[Now(Prestige, -2), Now(Readiness, -3)]).then("rubble", 200, 400),
                choose("Send diplomatic condolences", "Offer formal sympathy without committing treasury funds or assets.")
                    .does(&[Now(Prestige, -2)]).then("rubble", 200, 400),
            ]),
        step("rubble", "Reconstruction Funding Gap", "buildings",
            "Six months after the disaster in {place}, international media attention has faded while hundreds of thousands remain in temporary shelters. Donor governments are meeting to pledge long-term rebuilding funds.",
            &[
                choose("Fund permanent schools and clinics", "Commit multi-year reconstruction grants tied to resilient local building standards.")
                    .pay(5, 10).does(&[Now(Prestige, 5), With("all", 1), For(InfluenceGain, 20, 1000)]),
                choose("Finance regional early-warning networks", "Invest in coastal sensors, seismic monitoring, and civil-defence infrastructure.")
                    .pay(10, 6).does(&[Now(Prestige, 5), Science(40), Legit(2)]),
                choose("Conclude emergency assistance", "End foreign disaster spending and refocus resources on domestic priorities.")
                    .does(&[Now(Prestige, -1), Legit(-1)]),
            ]).echo(&[(Did("world_first"), "Your rapid initial relief deployment remains widely credited with saving lives across the disaster zone.")]),
    ]).again(9),
    chain("world_exodus", "Regional Refugee Crisis", World, &[Either(&[Over(G::Tension, 30), Dear(Good::Grain, 108)])], &[
        step("road", "Mass Displacement from {place}", "path",
            "Conflict and economic collapse in {place} have displaced hundreds of thousands of civilians across regional borders. Neighbouring states are overwhelmed, and international agencies are calling for burden-sharing.",
            &[
                choose("Establish a structured resettlement quota", "Admit vetted refugees under a fixed national intake programme with integration support.")
                    .pay(10, 12).does(&[Now(Prestige, 6), With("all", 1), Votes(-4), For(Income, 5, 1800)]).mark("world_doors").then("camp", 300, 550),
                choose("Finance frontline host countries", "Provide sustained bilateral aid to neighbouring states managing the bulk of the displacement.")
                    .pay(5, 14).does(&[Now(Prestige, 4), For(InfluenceGain, 20, 900), With("all", 1)]).then("camp", 300, 550),
                choose("Tighten border enforcement", "Halt asylum inflows and reinforce frontier security, drawing criticism abroad.")
                    .does(&[Votes(5), Mood(Of::Security, 4), Now(Prestige, -5), Mood(Of::Civic, -7), People(Folk::Minorities, -5)]).then("camp", 300, 550),
            ]),
        step("camp", "Protracted Displacement", "house",
            "Temporary refugee settlements have hardened into semi-permanent towns with limited legal status or employment. Host governments and aid agencies warn that an entire generation risks being left without education or work.",
            &[
                choose("Grant work permits and education access", "Integrate displaced families into the formal labour market and public schools.")
                    .pay(10, 6).odds(64, Desk, &[(Did("world_doors"), 10, "established resettlement agencies")], &[For(Income, 9, 2000), People(Folk::Minorities, 6), Now(Prestige, 4)], &[Votes(-7), Unrest(3)]),
                choose("Convene a regional peace conference", "Spend diplomatic capital to broker a political settlement enabling safe returns.")
                    .pay(25, 0).odds(44, Abroad, &[], &[Now(Prestige, 9), Now(Tension, -4), With("all", 2)], &[Now(Prestige, -3)]),
                choose("Renew temporary camp funding", "Maintain humanitarian relief without changing legal status or diplomatic strategy.")
                    .does(&[Now(Prestige, -1), Legit(-1)]),
            ]),
    ]).again(9).driven(&[(Over(G::Tension, 30), 10), (Dear(Good::Grain, 115), 8)]),
    chain("world_climate", "Global Climate Summit", World, &[Under(G::Tension, 55)], &[
        step("plane", "International Emissions Negotiations", "globe",
            "Delegations from nearly every nation have convened to negotiate binding emissions reductions. Major industrial economies are split over decarbonisation timelines, financing, and competitive trade disadvantages.",
            &[
                choose("Commit to unilateral emissions cuts", "Set ambitious national targets immediately to build diplomatic momentum.")
                    .pay(10, 10).does(&[Now(Prestige, 6), With("all", 2), Mood(Of::Civic, 9), Mood(Of::Business, -4)]).mark("world_pledge").then("bill", 700, 1100),
                choose("Condition targets on reciprocal compliance", "Agree to binding reductions only if rival major emitters accept verifiable limits.")
                    .odds(42, Abroad, &[], &[Now(Prestige, 8), With("all", 2), Mood(Of::Civic, 5)], &[Mood(Of::Civic, -4)]).then("bill", 700, 1100),
                choose("Protect domestic heavy industry", "Block binding caps to preserve short-term industrial competitiveness.")
                    .does(&[Mood(Of::Business, 7), Now(Prestige, -4), Mood(Of::Civic, -7), With("all", -1)]).then("bill", 700, 1100),
            ]),
        step("bill", "Extreme Weather Season", "fire",
            "Record heatwaves, drought, and wildfires have strained power grids, damaged grain harvests, and forced emergency municipal measures across multiple regions. Pressure for a concrete domestic response is mounting.",
            &[
                choose("Introduce carbon pricing", "Tax industrial and transport emissions to accelerate decarbonisation and raise transition revenue.")
                    .pay(20, 0).odds(54, Home, &[(Did("world_pledge"), 10, "existing climate framework")], &[Now(Cash, 20), Now(EnergyCapacity, 6), Mood(Of::Civic, 9), Science(40)], &[Unrest(9), Now(Approval, -4), Mood(Of::Labour, -5)]),
                choose("Invest in climate adaptation", "Fund flood defences, drought-resistant irrigation, and urban cooling infrastructure.")
                    .pay(5, 22).does(&[Now(FoodCapacity, 7), Legit(4), People(Folk::Farmers, 5)]),
                choose("Back clean-tech R&D", "Direct public grants toward grid storage, clean generation, and industrial efficiency breakthroughs.")
                    .pay(5, 14).does(&[Science(130), Now(EnergyCapacity, 2)]),
                choose("Treat it as a seasonal anomaly", "Avoid costly regulatory or fiscal changes and wait for normal weather patterns.")
                    .does(&[Mood(Of::Farmers, -6), Mood(Of::Civic, -5), Now(FoodCapacity, -3)]),
            ]),
    ]).again(9),
    chain("world_bread", "Global Food Crisis", World, &[Either(&[Dear(Good::Grain, 103), Dear(Good::Oil, 115), Over(G::Tension, 45)])], &[
        step("silo", "Simultaneous Harvest Failures", "grains",
            "Severe droughts across three major grain-exporting basins have doubled benchmark wheat prices. Importing nations face acute food inflation, and several exporters are weighing trade restrictions.",
            &[
                choose("Ban grain exports", "Keep domestic harvests at home to stabilise local food prices at the cost of regional relations.")
                    .does(&[Now(FoodCapacity, 4), Now(Approval, 2), Mood(Of::Farmers, -7), With("all", -3)]).then("field", 300, 600),
                choose("Subsidise staple foods", "Protect consumers from bread and grain inflation through temporary treasury subsidies.")
                    .pay(0, 18).does(&[People(Folk::Precarious, 8), Now(Approval, 3), Unrest(-4)]).then("field", 300, 600),
                choose("Release reserves to allied importers", "Sell surplus grain at pre-crisis prices to stabilise vulnerable trading partners.")
                    .odds(63, Desk, &[(Over(G::Food, 110), 15, "abundant domestic reserves")], &[Now(Prestige, 8), With("all", 3), Now(Cash, 8)], &[Now(FoodCapacity, -4), Now(Approval, -3), Now(Prestige, 3)]).mark("world_grain").then("field", 300, 600),
                choose("Let market prices clear", "Allow higher prices to stimulate farm output while leaving consumers to adjust.")
                    .does(&[Mood(Of::Farmers, 6), Unrest(5), People(Folk::Precarious, -7)]).then("field", 300, 600),
            ]),
        step("field", "Agricultural Modernisation", "tractor",
            "An ageing rural workforce and rising input costs threaten long-term domestic food output. The agriculture ministry proposes three competing models for the next generation of farming.",
            &[
                choose("Invest in rural infrastructure and farm credit", "Support family farms with modern logistics, rural broadband, and stable floor prices.")
                    .pay(5, 18).does(&[Mood(Of::Farmers, 10), Now(FoodCapacity, 8), People(Folk::Farmers, 6)]),
                choose("Back high-tech urban agriculture", "Subsidise vertical farming and precision agritech start-ups.")
                    .pay(5, 12).odds(48, Luck, &[(Over(G::Science, 25), 12, "strong research base")], &[Now(FoodCapacity, 10), Science(60)], &[Now(Cash, -3)]),
                choose("Encourage corporate consolidation", "Ease land-ownership rules to allow large agribusinesses to maximise economies of scale.")
                    .does(&[Now(FoodCapacity, 5), Mood(Of::Farmers, -8), Mood(Of::Business, 5)]),
            ]).echo(&[(Did("world_grain"), "Partner governments continue to cite your grain reserve sales during the crisis in trade negotiations.")]),
    ]).again(10).shakes(Shock::HarvestFailure, 25).driven(&[(Dear(Good::Grain, 108), 12)]),
];
