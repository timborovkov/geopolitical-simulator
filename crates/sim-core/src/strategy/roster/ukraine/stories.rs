//! Ukraine.
//!
//! Background around 1 January 2000: a parliament with a left-wing speaker and a centre
//! that no longer obeyed him, gas debts that Moscow and Kyiv counted differently, a last
//! reactor at Chornobyl that the state had promised to close, wages paid in goods,
//! regional business houses with newspapers of their own, Crimean Tatars returning to
//! Crimea from exile, and villages whose collective farm had just been dissolved. The
//! rest is fiction. Crimea is Ukrainian land in every line of it.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("ukr_two_halls", "A Divided Parliament", Nation("UKR"), &[], &[
        step("hall", "Two Rival Sessions", "gavel",
            "The parliamentary majority has walked out and is meeting in another building in Kyiv. The minority remains in the Rada with the speaker. Both groups passed laws this morning, and both have sent them to the president for signature.",
            &[
                choose("Recognise the majority", "The larger group's laws take effect, and the left protests.")
                    .pay(10, 0).does(&[Now(LegislativeSupport, 8), Mood(Of::Labour, -5), Legit(-2)]).mark("ukr_majority").then("seal", 400, 800),
                choose("Demand a joint session", "Refuse to sign any law until both groups meet in the same chamber.")
                    .odds(54, Home, &[(Over(G::Legitimacy, 45), 8, "both sides accept your mediation")], &[Now(LegislativeSupport, 5), Legit(5)], &[Now(LegislativeSupport, -5), Now(Administration, -1)]).then("seal", 400, 800),
                choose("Suspend both sessions", "Govern by decree for a time, against criticism from Western capitals.")
                    .does(&[Now(LegislativeSupport, -8), Now(Administration, 3), Legit(-6), With("USA", -4), With("DEU", -4)]).mark("ukr_closed_halls").then("seal", 400, 800),
            ]),
        step("seal", "The Referendum on Parliament", "scroll",
            "A petition with a very large number of signatures calls for a referendum. It would reduce the size of parliament and allow the president to dissolve it. Critics say that many of the signatures are false.",
            &[
                choose("Hold a fair referendum", "Accept whatever result an honest count produces.")
                    .only(VOTE).pay(15, 0).does(&[Legit(7), Votes(6), Now(LegislativeSupport, -4)]).then("tape", 600, 1000),
                choose("Hold it with a fixed result", "Presidential powers grow, but reports of fraud spread at home and abroad.")
                    .does(&[Now(Administration, 4), Legit(-6), Mood(Of::Civic, -8), With("all", -1)]).mark("ukr_eleven_in_ten").then("tape", 600, 1000),
                choose("Reject the petition", "Keep the current balance between president and parliament.")
                    .does(&[Legit(2), Now(LegislativeSupport, 4), Now(Administration, -1)]).then("tape", 600, 1000),
            ]),
        step("tape", "Secret Office Recordings", "ear",
            "Secret recordings from the president's office have been broadcast on the radio. The voices appear to discuss pressure on judges and illegal payments. Protesters have put up tents in the centre of Kyiv and demand an investigation.",
            &[
                choose("Publish them and allow a trial", "Accept a full investigation, which will cost several ministers their posts.")
                    .only(VOTE).pay(20, 0).does(&[Legit(9), Mood(Of::Civic, 8), Now(EliteSupport, -7), With("USA", 5), With("DEU", 4), Votes(-6)]),
                choose("Declare the recordings false", "Present an expert opinion and hope that the public believes it.")
                    .odds(42, Home, &[(Did("ukr_eleven_in_ten"), -12, "the referendum result was not believed"), (Did("ukr_majority"), 6, "the majority in parliament supports you")], &[Unrest(-3), Now(EliteSupport, 4)], &[Unrest(9), Legit(-8), With("USA", -6), Now(Approval, -5)]),
                choose("Clear the protest camp", "Police remove the tents, and Western governments condemn the action.")
                    .does(&[Unrest(-3), Legit(-7), Mood(Of::Civic, -10), With("all", -3), Mood(Of::Security, 4)]),
                choose("Ignore the recordings", "Refuse any comment and rely on loyal officials.")
                    .only(CLOSED).does(&[Loyal(5), Now(Prestige, -4), Mood(Of::Civic, -5)]),
            ]).echo(&[(Did("ukr_closed_halls"), "One recording includes the order to suspend parliament, which critics now quote.")]),
    ]),
    chain("ukr_valve", "The Gas Transit Dispute", Nation("UKR"), &[], &[
        step("bill", "The Disputed Gas Bill", "fire",
            "Russian gas crosses Ukraine on its way to Europe, and part of it is used in Ukrainian homes. Moscow has sent a large bill for this gas. The state gas company says that it owes less than half, and ministers disagree on the correct sum.",
            &[
                choose("Agree a sum, pay over ten years", "A compromise figure satisfies nobody fully but secures supply.")
                    .pay(15, 10).does(&[With("RUS", 8), Trust("RUS", 6), Now(EnergyCapacity, 2), Legit(3)]).mark("ukr_paid_gas").then("winter", 500, 900),
                choose("Pay with bombers and missiles", "Hand over aircraft and missiles inherited from the Soviet Union to reduce the debt.")
                    .does(&[Now(Air, -3), With("RUS", 6), With("USA", 3), Now(Prestige, -3), Mood(Of::Security, -5)]).mark("ukr_paid_gas").then("winter", 500, 900),
                choose("Go to arbitration in Stockholm", "Let a court decide, although the case could take years and may be lost.")
                    .pay(5, 5).odds(50, Desk, &[(Over(G::Administration, 60), 8, "complete contract records")], &[Now(Cash, 14), Now(Prestige, 3), With("RUS", -4)], &[Now(Cash, -14), With("RUS", -6)]).then("winter", 500, 900),
            ]),
        step("winter", "A Winter Supply Crisis", "drop",
            "During a severe frost, the pressure in the pipelines is falling. Moscow says that it has cut only Ukraine's share, while customers in Vienna report shortages. In Kharkiv, families in unheated flats are moving in together.",
            &[
                choose("Keep gas flowing to Europe", "Protect Ukraine's reputation as a transit country while homes at home go cold.")
                    .does(&[With("DEU", 8), With("FRA", 5), Region("europe", 2), Now(Approval, -7), Unrest(5)]).mark("ukr_reliable").then("store", 600, 1000),
                choose("Take gas for Ukrainian homes", "Heat homes first, at the cost of trust in Moscow and Western Europe.")
                    .does(&[Now(Approval, 5), With("RUS", -7), With("DEU", -6), With("FRA", -4), Mood(Of::Labour, 5)]).then("store", 600, 1000),
                choose("Invite international monitors", "Let observers read the meters on both sides to establish who is responsible.")
                    .pay(20, 0).odds(56, Abroad, &[(Did("ukr_paid_gas"), 14, "the last bill was settled")], &[Now(Prestige, 7), With("DEU", 6), With("RUS", 2), Legit(4)], &[Now(EnergyCapacity, -4), Unrest(5), With("RUS", -4)]).then("store", 600, 1000),
            ]),
        step("store", "Underground Gas Storage", "vault",
            "Ukraine owns some of the largest underground gas stores in Europe, near Stryi. A Russian company, a Western group and a buyer with unknown owners have all made offers. The government must decide who should control them.",
            &[
                choose("Keep them in state hands", "Invest in the stores and rent space to foreign customers.")
                    .pay(5, 26).does(&[Now(EnergyCapacity, 8), For(Income, 10, 2400), With("RUS", -3)]),
                choose("Share them with both sides", "Form a joint company with Russian and Western partners.")
                    .pay(15, 0).odds(52, Abroad, &[(Did("ukr_reliable"), 12, "the West values reliable transit")], &[With("RUS", 7), With("DEU", 7), Now(Cash, 25), Now(EnergyCapacity, 4)], &[Now(LegislativeSupport, -6), Mood(Of::Civic, -5)]),
                choose("Sell to the unknown buyer", "The price is high, but the state loses control of a strategic asset.")
                    .does(&[Now(Cash, 40), Legit(-7), Now(EnergyCapacity, -4), Mood(Of::Business, 6)]),
            ]),
    ]).driven(&[(Dear(Good::Gas, 110), 10)]).again(12),
    chain("ukr_reactor", "Closing Chornobyl", Nation("UKR"), &[], &[
        step("key", "The Last Working Reactor", "atom",
            "One reactor at Chornobyl still runs and supplies five per cent of the country's power. Western governments want it closed and have promised money. The plant employs an entire town, and its managers insist that it is safe.",
            &[
                choose("Close it on the agreed date", "Keep the promise to Western partners and accept the loss of power and jobs.")
                    .does(&[Now(EnergyCapacity, -4), With("DEU", 8), With("FRA", 7), With("USA", 6), Mood(Of::Labour, -5)]).mark("ukr_key_turned").then("town", 500, 900),
                choose("Close it after payment", "Wait for the promised money first, at the risk of a long dispute.")
                    .pay(10, 0).odds(50, Abroad, &[], &[Now(Cash, 40), Now(EnergyCapacity, -4), With("DEU", 3)], &[With("DEU", -6), With("FRA", -6), Now(Prestige, -4)]).then("town", 500, 900),
                choose("Keep it running", "Protect power supply and jobs, against strong Western objections.")
                    .does(&[Now(EnergyCapacity, 2), With("DEU", -8), With("FRA", -7), With("USA", -5), Mood(Of::Labour, 5), Mood(Of::Civic, -5)]).mark("ukr_unit_runs").then("town", 500, 900),
            ]),
        step("town", "The Future of Slavutych", "buildings",
            "The town of Slavutych was built after the accident for the workers of the plant. Its twenty-five thousand residents now face a future without their main employer. The town council asks the government for a plan.",
            &[
                choose("Create a tax-free zone", "Attract new firms with low taxes and simple rules.")
                    .pay(5, 14).odds(54, Desk, &[(Over(G::Administration, 55), 8, "clear and simple rules")], &[Plant(Good::Electronics, 1), Mood(Of::Labour, 6), Now(Approval, 3)], &[Legit(-3), Now(Cash, -8)]).then("roof", 600, 1000),
                choose("Employ them at the site", "Pay the town's workers to monitor and secure the ruined reactor for decades.")
                    .pay(0, 14).does(&[Mood(Of::Labour, 7), Science(40), With("all", 1)]).then("roof", 600, 1000),
                choose("Help families to move away", "Support relocation to larger cities and let the town shrink.")
                    .does(&[Mood(Of::Labour, -8), Unrest(3), For(Income, 4, 900)]).then("roof", 600, 1000),
            ]),
        step("roof", "A New Shelter for the Ruin", "house",
            "The concrete cover over the destroyed reactor was built in haste and now lets in rain. Engineers propose a huge steel arch that would be assembled nearby and moved over the ruin on rails. It would need money from many countries.",
            &[
                choose("Raise funds and build the arch", "Seal the ruin safely for a century with international support.")
                    .pay(25, 10).odds(60, Abroad, &[(Did("ukr_key_turned"), 15, "the plant was closed as promised"), (Did("ukr_unit_runs"), -20, "the last reactor is still running")], &[Now(Prestige, 10), Legit(6), With("all", 4), Science(60)], &[Now(Cash, -20), Now(Prestige, -3)]),
                choose("Repair the existing cover", "Cheaper for now, but experts warn that it will not last.")
                    .pay(0, 5).does(&[Now(Administration, 1), Mood(Of::Civic, -4), With("DEU", -3)]),
                choose("Open the area to visitors", "Guided tours bring some income and draw criticism from survivors.")
                    .does(&[For(Income, 5, 1200), Now(Prestige, -2), Mood(Of::Civic, -3)]),
            ]),
    ]),
    chain("ukr_key", "The Return to Crimea", Nation("UKR"), &[Over(G::Course, 2)], &[
        step("tent", "Homes for Returning Families", "house",
            "Thousands of Crimean Tatar families have returned to southern Ukraine and are building houses without permits outside Simferopol. Their parents and grandparents were deported in May 1944. Their former homes have belonged to other people for decades.",
            &[
                choose("Grant land, papers and roads", "Legalise the settlements and connect them to public services.")
                    .pay(10, 16).does(&[People(Folk::Minorities, 13), Unrest(-7), With("TUR", 8), Legit(4), Mood(Of::CivilService, -4)]).mark("ukr_street").then("school", 600, 1000),
                choose("Build new flats", "Offer housing on the edge of the city instead of land for family houses.")
                    .pay(0, 12).does(&[People(Folk::Minorities, 5), Unrest(-2), With("TUR", 3)]).then("school", 600, 1000),
                choose("Leave it to the courts", "Each plot becomes a separate case, and the families lose patience.")
                    .does(&[People(Folk::Minorities, -10), Unrest(5), With("TUR", -5), Mood(Of::CivilService, 3)]).then("school", 600, 1000),
            ]),
        step("school", "Teaching in Crimean Tatar", "book",
            "A small school asks for permission to teach in Crimean Tatar. It has six pupils, one teacher and very old textbooks. Neighbouring schools question the expense, while community leaders see it as a test of equal treatment.",
            &[
                choose("Fund fifteen schools", "Print new textbooks and train teachers for the language.")
                    .pay(5, 12).does(&[People(Folk::Minorities, 10), Mood(Of::Civic, 7), Science(25), With("TUR", 4), Now(LegislativeSupport, -3)]).mark("ukr_dictionary").then("quay", 700, 1100),
                choose("Offer two lessons a week", "Provide optional lessons in every school that asks for them.")
                    .does(&[People(Folk::Minorities, 4), Mood(Of::Civic, 2), Mood(Of::Professionals, -2)]).then("quay", 700, 1100),
                choose("Keep one national timetable", "Teach all pupils in the same languages, against the wishes of the community.")
                    .does(&[People(Folk::Minorities, -9), Mood(Of::Civic, -5), Mood(Of::CivilService, 3)]).then("quay", 700, 1100),
            ]),
        step("quay", "Pressure in Sevastopol", "anchor",
            "The Ukrainian navy shares the bay of Sevastopol with the Russian fleet, which rents its base. Groups from outside have been holding rallies on the quay that question Ukraine's authority. Local mayors ask Kyiv for stronger support.",
            &[
                choose("Invest in public services", "Open courts, clinics and a coastguard base to show that the state is present.")
                    .pay(10, 22).does(&[Unrest(-9), Legit(6), Now(Navy, 3), With("RUS", -5), People(Folk::Minorities, 6), Mood(Of::Security, 6)]),
                choose("Enforce the lease terms", "Demand that the fleet stays out of local politics, as the lease requires.")
                    .pay(15, 0).odds(52, Abroad, &[(Likes("RUS", 25), 10, "Moscow wants good relations"), (Did("ukr_street"), 7, "local communities support Kyiv")], &[Now(Prestige, 6), Unrest(-5), With("RUS", 2), Legit(4)], &[With("RUS", -9), Unrest(5), Now(Tension, 2)]),
                choose("Ignore the rallies", "Avoid a dispute with Moscow, although the rallies will return.")
                    .does(&[Unrest(5), With("RUS", 4), Mood(Of::Security, -5), Legit(-3)]),
            ]).echo(&[(Did("ukr_dictionary"), "The Crimean Tatar schools have invited you to their first joint concert."), (Did("ukr_street"), "The new settlements outside Simferopol now have roads, water and street names.")]),
    ]),
    chain("ukr_grandchildren", "Workers Abroad and Reform", Nation("UKR"), &[Over(G::Course, 9)], &[
        step("shutters", "Families Left Behind", "envelope",
            "In western villages, many children live with their grandparents because their mothers work in Italy. The money they send home keeps whole districts alive. Teachers and priests ask the government to help these families live together again.",
            &[
                choose("Lend to those who return", "Offer start-up loans to emigrants who open a business at home.")
                    .pay(5, 16).odds(52, Desk, &[(Over(G::Administration, 65), 9, "permits are issued quickly")], &[For(Income, 11, 1600), People(Folk::Workers, 7), Now(Approval, 4)], &[Now(Cash, -8), Now(Approval, -2)]).mark("ukr_bakery").then("yard", 600, 1000),
                choose("Agree legal work with Italy", "Secure residence papers, pensions and holidays for workers abroad.")
                    .pay(15, 0).does(&[With("ITA", 8), With("DEU", 3), For(Income, 6, 1400), Mood(Of::Faith, -3)]).then("yard", 600, 1000),
                choose("Leave things as they are", "The money keeps coming, but the villages continue to lose young adults.")
                    .does(&[For(Income, 7, 1200), People(Folk::Farmers, -6), Now(Approval, -3)]).then("yard", 600, 1000),
            ]),
        step("yard", "Pollution at the Steelworks", "gear",
            "The steelworks in Kryvyi Rih pollutes the air for sixty thousand residents. Its owner is one of the richest men in the country. A group of workers has collected signatures for higher taxes and modern filters.",
            &[
                choose("Tax the works, demand filters", "Face the owner's lawyers and allies in return for cleaner air and more revenue.")
                    .pay(20, 0).odds(50, Desk, &[(Over(G::Legitimacy, 55), 10, "courts trust the government")], &[For(Income, 12, 2000), Legit(6), Mood(Of::Labour, 7), Mood(Of::Business, -7)], &[Now(EliteSupport, -6), Plant(Good::Steel, -1)]).then("square", 600, 1000),
                choose("Make the owner governor", "Gain his support and investment, while critics speak of a sale of public office.")
                    .does(&[Mood(Of::Business, 8), Legit(-6), Plant(Good::Steel, 1), Mood(Of::Civic, -6)]).mark("ukr_peacock").then("square", 600, 1000),
                choose("Ask for goodwill measures", "The owner opens his park to the public, but the pollution continues.")
                    .does(&[Now(Approval, 2), Mood(Of::Labour, 2), Mood(Of::Business, -3)]).then("square", 600, 1000),
            ]),
        step("square", "Protest in the Capital", "people",
            "A demonstration by students has grown to a hundred thousand people in the centre of Kyiv. They have set up kitchens and tents and intend to stay. They demand honest government and an answer from you in person.",
            &[
                choose("Meet the protesters", "Speak on the square and promise specific reforms.")
                    .pay(20, 0).odds(56, Home, &[(Did("ukr_bakery"), 10, "returning workers support reform"), (Did("ukr_peacock"), -12, "anger over the steel owner's power")], &[Legit(10), Unrest(-12), Now(Prestige, 6), Mood(Of::Civic, 9)], &[Now(Approval, -6), Unrest(6)]),
                choose("Call new elections", "The protest ends peacefully, and parliament is dissolved.")
                    .only(VOTE).does(&[Legit(6), Unrest(-8), Now(LegislativeSupport, -8), Votes(-5)]),
                choose("Wait for the cold weather", "Avoid a decision, while the protest camp prepares for winter.")
                    .does(&[Unrest(7), Legit(-5), Now(Administration, -1), Mood(Of::Security, 3)]),
                choose("Cut power to the square", "The protesters stay, and the crackdown is condemned around the world.")
                    .only(CLOSED).does(&[Loyal(-6), Unrest(9), Legit(-9), With("all", -4)]),
            ]),
    ]).again(20),
];
