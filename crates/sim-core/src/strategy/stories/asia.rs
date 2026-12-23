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
    chain("chn_door", "The Door to the World", Nation("CHN"), &[], &[
        step("terms", "Nine Hundred Pages of Tariffs", "scroll",
            "To join the world's trading club China must open its markets for cars, wheat and insurance. The chief negotiator has gone grey in the talks. He started them with black hair, he points out, and with a different haircut.",
            &[
                choose("Sign, and let the competition in", "Foreign rules to break habits that no decree could.")
                    .pay(20, 0).does(&[For(Income, 20, 2200), Mood(Of::Business, 8), Mood(Of::Farmers, -6), With("USA", 6), With("DEU", 4)]).mark("chn_joined").then("port", 700, 1100),
                choose("Bargain for longer protection", "Another winter in Geneva. Bring a coat.")
                    .odds(55, Abroad, &[(Likes("USA", 10), 8, "Washington is in the mood")], &[For(Income, 16, 2200), Mood(Of::Farmers, 4), Now(Prestige, 3)], &[With("USA", -4), For(Income, 5, 1200)]).then("port", 700, 1100),
                choose("Put the treaty to parliament, article by article", "On page four hundred a deputy from Gansu finds a mistake.")
                    .only(VOTE).pay(15, 0).does(&[Legit(5), For(Income, 14, 2000), Votes(3)]).then("port", 700, 1100),
                choose("Let one coastal province try it first", "If it fails, it was a provincial matter.")
                    .only(CLOSED).pay(8, 0).does(&[For(Income, 11, 1800), Loyal(2), Plant(Good::Consumer, 1)]).then("port", 700, 1100),
                choose("Stay outside a little longer", "The door has been there for five thousand years.")
                    .does(&[Mood(Of::CivilService, 5), Loyal(4), For(Income, -6, 900)]).then("port", 700, 1100),
            ]),
        step("port", "Containers to the Horizon", "package",
            "The port of a former fishing village now loads a ship every forty minutes. Half the world's toys, shirts and hair dryers are in those boxes. Foreign guests photograph the cranes. Then they photograph the labels, with less joy.",
            &[
                choose("Cheaper, faster, more", "The margin is one cent. There are many cents.")
                    .does(&[Plant(Good::Consumer, 3), Now(Cash, 15), With("USA", -6), Mood(Of::Labour, -5)]).mark("chn_cheap").then("copy", 800, 1200),
                choose("Move up: machines, chips, brands", "Subsidies, laboratories and the best engineers of thirty provinces.")
                    .pay(10, 20).does(&[Plant(Good::Electronics, 2), Plant(Good::Machinery, 1), Science(80)]).mark("chn_upmarket").then("copy", 800, 1200),
                choose("Send the money inland", "The coast is rich. The coast knows it.")
                    .pay(5, 18).does(&[People(Folk::Farmers, 7), Unrest(-4), Legit(3)]).then("copy", 800, 1200),
            ]),
        step("copy", "A Handbag and a High-Speed Train", "gear",
            "In one week a French lawyer has complained about a handbag and a Japanese engineer about a locomotive. The handbag was very good. So, says the engineer through his teeth, was the locomotive.",
            &[
                choose("Protect patents seriously", "Our own inventors have begun to ask for it. That is new.")
                    .pay(15, 0).does(&[With("JPN", 6), With("FRA", 5), With("USA", 5), Science(40), Mood(Of::Professionals, 5)]),
                choose("Buy the companies instead", "The quickest way to stop copying a thing is to own it.")
                    .pay(5, 20).odds(58, Abroad, &[(Did("chn_upmarket"), 10, "your firms know what to do with it")], &[Plant(Good::Machinery, 2), Science(60)], &[With("DEU", -6), With("USA", -6), Now(Prestige, -2)]),
                choose("We have different traditions", "Imitation is a form of respect, and of transport.")
                    .does(&[Plant(Good::Vehicles, 1), With("JPN", -7), With("FRA", -5), With("USA", -5), Trust("DEU", -5)]),
            ]).echo(&[(Did("chn_joined"), "The club you joined has a court for this, and the court has a waiting room.")]),
    ]),
    chain("chn_bowl", "The Iron Rice Bowl", Nation("CHN"), &[], &[
        step("gate", "A Factory with a Kindergarten", "factory",
            "The tractor works in the north-east has forty thousand employees, two hospitals, a brass band and no customers. For three generations it has issued apartments, weddings and coal. The bank would like to stop lending it money to pay the interest.",
            &[
                choose("Close it and pay settlements", "Twenty thousand yuan and a certificate for thirty years.")
                    .pay(0, 15).does(&[Unrest(7), People(Folk::Workers, -8), For(Income, 14, 1800)]).mark("chn_closed").then("square", 300, 600),
                choose("Keep the big, free the small", "The state holds the steel. Whoever dares may have the noodle factory.")
                    .pay(20, 0).does(&[For(Income, 9, 1800), Unrest(3), Mood(Of::Business, 6)]).then("square", 400, 700),
                choose("Another loan", "The band plays on, on credit.")
                    .does(&[People(Folk::Workers, 3), For(Income, -10, 1200), Loyal(2)]).then("square", 400, 700),
            ]),
        step("square", "Men with Medals", "medal",
            "Several thousand former model workers have sat down in front of the provincial government. They wear their medals. They have brought folding chairs, tea and a petition that quotes the constitution correctly.",
            &[
                choose("Pay the pensions they were promised", "Today, in cash, from the provincial governor's reception budget.")
                    .pay(0, 18).does(&[People(Folk::Workers, 9), Unrest(-7), Legit(5)]).mark("chn_pensions").then("net", 700, 1100),
                choose("Send a vice-premier with a chair of his own", "He sits. He listens. He is out of practice at both.")
                    .odds(60, Home, &[(Happy(Of::Labour, 50), 8, "they still expect an answer")], &[Unrest(-6), Legit(4)], &[Unrest(6), Loyal(-3)]).then("net", 700, 1100),
                choose("Arrest three, promise the rest", "The method has a long history, and so do they.")
                    .does(&[Unrest(-3), Legit(-5), People(Folk::Workers, -6), Mood(Of::Civic, -6)]).then("net", 700, 1100),
            ]),
        step("net", "Who Catches Them?", "heart",
            "The factory used to be hospital, pension and school. Now a cough costs a year's wages, so people save every coin instead of spending it. The planners call it a high savings rate. The planners have insurance.",
            &[
                choose("Health insurance for eight hundred million", "Thin, but for everybody.")
                    .pay(10, 25).does(&[People(Folk::Farmers, 9), People(Folk::Workers, 6), For(Income, 8, 2000), Legit(5)]),
                choose("Let the provinces find a way", "Thirty-one ways, of which four will work.")
                    .odds(50, Desk, &[(Did("chn_pensions"), 10, "the last promise was kept")], &[For(Income, 8, 1500), Now(Administration, 1)], &[Legit(-4), People(Folk::Precarious, -5)]),
                choose("Praise thrift", "It built the wall, after all.")
                    .does(&[For(Income, 4, 1000), People(Folk::Precarious, -5)]),
            ]).echo(&[(Did("chn_closed"), "Where the tractor works stood there is a shopping street. The brass band busks there on Sundays.")]),
    ]),
    chain("chn_floating", "The Floating People", Nation("CHN"), &[Over(G::Years, 2)], &[
        step("station", "The Longest Night of the Year", "people",
            "Before the spring festival a hundred million people want to go home at once, with luggage. They build the cities all year and may not live in them: their papers say village. A boy of eleven stands at the station with a sign for a father he knows from photographs.",
            &[
                choose("Let them settle where they work", "One paper for everyone. The mayors have turned pale.")
                    .pay(25, 12).odds(55, Desk, &[], &[People(Folk::Precarious, 11), For(Income, 14, 2200), Legit(5)], &[Unrest(6), People(Folk::Clerks, -6)]).mark("chn_papers").then("school", 700, 1100),
                choose("Open it in small towns first", "Crossing the river by feeling the stones.")
                    .pay(10, 0).does(&[People(Folk::Precarious, 5), For(Income, 6, 1800)]).then("school", 700, 1100),
                choose("Order needs papers", "And trains need standing room.")
                    .does(&[Mood(Of::Security, 5), People(Folk::Precarious, -6), Loyal(3)]).then("school", 700, 1100),
            ]),
        step("school", "The School in the Container", "graduation",
            "Behind a building site someone teaches sixty migrant children in a container. She has no licence. She has, however, sixty children who can do fractions. The district wants to demolish the container. For their safety.",
            &[
                choose("License her, and build a real school", "She will be the headmistress. She already is.")
                    .pay(5, 12).does(&[Science(50), People(Folk::Precarious, 8), Legit(4)]).then("village", 800, 1200),
                choose("Look away", "The most humane instrument of administration.")
                    .does(&[People(Folk::Precarious, 1), Now(Administration, -1)]).then("village", 800, 1200),
                choose("Demolish it", "The regulation is quite clear. The children count the bricks.")
                    .does(&[People(Folk::Precarious, -8), Mood(Of::Civic, -8), Loyal(1)]).then("village", 700, 1100),
            ]),
        step("village", "The Field Nobody Hoes", "tractor",
            "In the villages live the old and the very young. The land belongs to the collective, the mayor has sold it to a developer, and an old man has parked his ploughshare across the road. There are a great many old men and a great many roads.",
            &[
                choose("Give farmers firm title for seventy years", "What is on paper can be mortgaged, inherited and defended.")
                    .pay(20, 0).does(&[Mood(Of::Farmers, 11), Loyal(-5), Now(FoodCapacity, 5), Legit(4)]),
                choose("Hang a mayor out to dry", "The most corrupt one. Selecting him will take time.")
                    .odds(65, Desk, &[(Did("chn_papers"), 6, "fewer people are at a mayor's mercy")], &[Legit(6), Unrest(-5)], &[Loyal(-6), Unrest(3)]),
                choose("Let villages elect who sells the land", "The old man stands. So does his ploughshare, as an emblem.")
                    .only(VOTE).pay(10, 0).does(&[Mood(Of::Farmers, 9), Votes(6), Legit(4), For(Income, -4, 900)]),
                choose("A petition office in every county", "With a form, a number and a chair. The chair is new.")
                    .only(CLOSED).pay(5, 3).odds(56, Desk, &[], &[Unrest(-6), Legit(4)], &[Unrest(4), Loyal(-2)]),
                choose("Growth needs land", "It is the old man's turn to move. He has moved four times already.")
                    .does(&[For(Income, 12, 1500), Mood(Of::Farmers, -10), Unrest(6)]),
            ]),
    ]),
    chain("chn_strait", "The Strait", Nation("CHN"), &[Over(G::Years, 3), Peace], &[
        step("flight", "The First Direct Flight", "airplane",
            "Taiwanese firms build half their gadgets on the mainland, yet their managers fly home by way of Hong Kong because there is no direct route. An airline asks for one. A small matter, says the airline. In the strait there are no small matters.",
            &[
                choose("Allow it, without political conditions", "No flags, no speeches, only tomato juice.")
                    .pay(15, 0).does(&[Land("TWN", 8, 4), Heat(At::Taiwan, -12), Mood(Of::Business, 6), Mood(Of::Security, -4), With("USA", 3)]).mark("chn_flights").then("poll", 700, 1200),
                choose("Only if they accept a formula", "One sentence, on which three lawyers have worked since 1992.")
                    .odds(42, Abroad, &[], &[Land("TWN", 6, 2), Heat(At::Taiwan, -8), Now(Prestige, 4)], &[Heat(At::Taiwan, 6), Land("TWN", -3, 0)]).then("poll", 700, 1200),
                choose("Refuse", "One should not get used to things before they are settled.")
                    .does(&[Loyal(3), Mood(Of::Security, 3), Heat(At::Taiwan, 3)]).then("poll", 700, 1200),
            ]),
        step("poll", "Election Posters in Taipei", "megaphone",
            "Taiwan is electing a government, and a candidate is speaking about things Beijing would rather nobody spoke about. The admirals propose manoeuvres. An old diplomat reminds the table that the last ones won that sort of candidate five points.",
            &[
                choose("Say nothing for six weeks", "It is the hardest order you have ever given the Foreign Ministry.")
                    .does(&[Heat(At::Taiwan, -8), Land("TWN", 4, 2), Mood(Of::Security, -5), Loyal(-3)]).then("table", 800, 1300),
                choose("Manoeuvres, well away from the coast", "Far enough to deny, near enough to film.")
                    .odds(40, Force, &[], &[Loyal(6), Now(Prestige, 3), Heat(At::Taiwan, 10)], &[Heat(At::Taiwan, 18), Land("TWN", -8, -4), With("USA", -8), With("JPN", -8)]).then("table", 800, 1300),
                choose("Invite the opposition to tea", "Panda diplomacy, without the panda. For now.")
                    .pay(15, 0).odds(58, Abroad, &[(Did("chn_flights"), 12, "families fly back and forth every week")], &[Land("TWN", 8, 0), Heat(At::Taiwan, -6)], &[Land("TWN", -4, 0)]).then("table", 800, 1300),
            ]),
        step("table", "What Do We Leave Our Grandchildren?", "handshake",
            "The old diplomat is retiring. In his last hour he says what one can only say in a last hour: that a question one cannot solve can be left in good condition. The generals are looking at the clock.",
            &[
                choose("A treaty of calm waters", "No force, no fait accompli, fifty years. Both sides keep their maps.")
                    .pay(35, 0).odds(40, Abroad, &[(Did("chn_flights"), 15, "there is much to lose on both shores"), (Cool(At::Taiwan, 40), 8, "the strait is quiet")], &[Heat(At::Taiwan, -30), Now(Tension, -6), Now(Prestige, 10), Loyal(-4), With("USA", 8)], &[Loyal(-6), Now(Prestige, -3)]),
                choose("Trade so much that nobody can afford a quarrel", "The most patient weapon in the arsenal.")
                    .pay(10, 8).does(&[Land("TWN", 6, 3), For(Income, 10, 1600), Heat(At::Taiwan, -6)]),
                choose("Build ships", "The grandchildren will be able to choose. That is what one says.")
                    .pay(0, 22).does(&[Now(Navy, 6), Heat(At::Taiwan, 8), With("JPN", -5), Now(Tension, 2)]),
                choose("Thank him and close the file", "It is a thick file. It closes with a sound.")
                    .does(&[Loyal(2)]),
            ]),
    ]),
    chain("chn_grey", "Old Before Rich", Nation("CHN"), &[Over(G::Years, 10)], &[
        step("child", "Four Grandparents, Two Parents, One Child", "people",
            "For a generation the rule has been one child. It was obeyed. Now a demographer has drawn a family tree standing on its head and asks who, in thirty years, will push whom in which wheelchair.",
            &[
                choose("End the rule", "The commission that enforced it has half a million staff. They have asked what they do now.")
                    .pay(25, 0).does(&[People(Folk::Clerks, 7), Legit(6), Mood(Of::CivilService, -7)]).mark("chn_children").then("robots", 900, 1400),
                choose("Allow two, on application", "In triplicate.")
                    .does(&[People(Folk::Clerks, 2), Loyal(2)]).then("robots", 900, 1400),
                choose("Raise pensions first", "The old are here already.")
                    .pay(0, 22).does(&[People(Folk::Pensioners, 11), Legit(3)]).then("robots", 900, 1400),
            ]),
        step("robots", "The Workshop Without Workers", "gear",
            "A plant in Dongguan has replaced nine workers in ten with orange robot arms. The tenth oils them. He is forty-nine and very proud. The provincial statistician asks where to enter the arms.",
            &[
                choose("The best robots in the world must be ours", "Including the orange paint.")
                    .pay(10, 22).odds(60, Desk, &[(Did("chn_upmarket"), 15, "the laboratories were built in time")], &[Plant(Good::Machinery, 3), Science(100), For(Income, 14, 2000)], &[Unrest(5), Now(Cash, -8)]),
                choose("Build where hands are still cheap", "Railways, ports and factories from Laos to Ethiopia.")
                    .pay(15, 20).does(&[Region("southeast_asia", 5), Region("africa", 5), With("IND", -5), With("USA", -4)]),
                choose("Slow it down", "Growth of four percent. The word does not exist in the planning ministry.")
                    .does(&[People(Folk::Workers, 6), For(Income, -8, 1200), Mood(Of::Labour, 5)]),
            ]).echo(&[(Did("chn_children"), "There are more children than the pessimists feared, and fewer than the posters hoped.")]),
    ]),
    // ---- Japan -------------------------------------------------------------------
    chain("jpn_banks", "The Ledger of the Living Dead", Nation("JPN"), &[], &[
        step("ledger", "A Golf Course on the Balance Sheet", "bank",
            "On the books of a venerable bank stands a golf course in Hokkaido, valued at the price of 1989. There is snow on it, and a bear. If one wrote down all such golf courses honestly, four banks would be gone by Friday.",
            &[
                choose("Write them down honestly", "A black Friday, and then a Monday that is really a Monday.")
                    .pay(20, 30).does(&[Now(Approval, -4), Mood(Of::Business, -8), For(Income, 20, 2200), Legit(4)]).mark("jpn_honest").then("street", 600, 1000),
                choose("Merge the weak into the strong", "The result is large. Nobody says strong any more.")
                    .pay(10, 12).odds(50, Desk, &[], &[For(Income, 12, 1800)], &[For(Income, -6, 1200), Mood(Of::Business, -4)]).then("street", 600, 1000),
                choose("Wait for land prices to rise", "The bear has been waiting too.")
                    .does(&[For(Income, -8, 1200), Now(EliteSupport, 4)]).then("street", 600, 1000),
            ]),
        step("street", "Shutters Down", "buildings",
            "In provincial towns the shopping arcades have closed, one shutter after another. Prices fall every year, so people wait to buy, so prices fall. An economist proposes throwing money out of helicopters. He has costed the helicopters.",
            &[
                choose("Print money until prices turn", "The central bank bows, and asks for that in writing.")
                    .pay(15, 0).odds(52, Home, &[(Did("jpn_honest"), 15, "the banks can lend again")], &[For(Income, 14, 1800), Now(Approval, 3)], &[People(Folk::Pensioners, -6), For(Income, -4, 900)]).then("youth", 700, 1100),
                choose("Bridges to small islands", "The last one has a population of eleven, and now a motorway exit.")
                    .pay(0, 28).does(&[Mood(Of::Labour, 6), Votes(6), For(Income, 6, 800), Plant(Good::Steel, 1)]).then("youth", 700, 1100),
                choose("Call an election on it", "Twelve days, white gloves, a loudspeaker van in every street.")
                    .only(VOTE).pay(20, 2).odds(50, Circle, &[], &[Votes(12), Now(LegislativeSupport, 6), Legit(3)], &[Votes(-10), Now(LegislativeSupport, -5)]).then("youth", 700, 1100),
                choose("Fix prices by decree", "They stop falling. So do the customers through the door.")
                    .only(CLOSED).does(&[For(Income, -7, 900), Mood(Of::Business, -7), Loyal(3)]).then("youth", 700, 1100),
                choose("Endure", "It is a national talent and a poor policy.")
                    .does(&[For(Income, -6, 900), Legit(-2)]).then("youth", 700, 1100),
            ]),
        step("youth", "Hired by the Day", "briefcase",
            "The old have jobs for life. The young have contracts for a month, a rented bed and a degree in law. One of them has written a novel about sorting parcels at night. It has sold a million copies, most of them by post.",
            &[
                choose("Equal pay for equal work", "Six words in Japanese. Employers have found nine objections to them.")
                    .pay(20, 0).does(&[People(Folk::Precarious, 9), People(Folk::Students, 6), Mood(Of::Business, -6), Legit(4)]),
                choose("Back founders instead of firms", "Failure must be allowed. There is a form for it now.")
                    .pay(5, 12).odds(50, Luck, &[(Did("jpn_honest"), 10, "there is fresh capital about")], &[Plant(Good::Electronics, 2), Science(80)], &[Now(Cash, -3)]),
                choose("Let the generation wait its turn", "It has been told so for eleven years.")
                    .does(&[People(Folk::Students, -8), Now(EliteSupport, 3)]),
            ]),
    ]),
    chain("jpn_article", "The Ninth Article", Nation("JPN"), &[Over(G::Years, 1)], &[
        step("tanker", "The Admiral Who May Not Say Navy", "anchor",
            "The constitution renounces war. The country therefore has no navy, merely one of the largest self-defence fleets on earth. A partner asks for tankers for a mission far from home. The legal department has worked through the night and found that the sea is, strictly speaking, water.",
            &[
                choose("Send the tankers", "They will refuel, wave and come home.")
                    .pay(15, 5).does(&[With("USA", 9), With("CHN", -5), Now(Prestige, 3), Mood(Of::Civic, -6)]).mark("jpn_sent").then("text", 800, 1300),
                choose("Send doctors and engineers", "Nobody has ever protested against a well.")
                    .pay(5, 10).does(&[Now(Prestige, 4), With("all", 1), With("USA", -2)]).then("text", 800, 1300),
                choose("Decline, with regret", "A very deep bow, by fax.")
                    .does(&[With("USA", -6), With("CHN", 3), Mood(Of::Civic, 6)]).then("text", 800, 1300),
            ]),
        step("text", "One Sentence, Seventy Characters", "scroll",
            "For half a century nobody has changed a comma of the constitution. Your party has been promising to for just as long. Outside parliament stand grandmothers with candles, and opposite them men with loudspeakers on a lorry. The grandmothers are louder.",
            &[
                choose("Put the change to the people", "Two thirds of both houses, then everyone. Then, perhaps, you.")
                    .pay(35, 3).odds(36, Circle, &[(Over(G::Tension, 40), 14, "the world looks dangerous"), (Hot(At::Korea, 55), 10, "missiles have flown over the sea")], &[Now(Readiness, 8), Now(Navy, 5), With("CHN", -14), With("PRK", -8), With("USA", 6)], &[Votes(-12), Now(Approval, -4)]).then("isle", 800, 1200),
                choose("Interpret it afresh", "The words stay. They only mean something else now.")
                    .pay(15, 0).does(&[Now(Readiness, 5), Legit(-4), With("USA", 5), With("CHN", -7), Mood(Of::Civic, -7)]).then("isle", 800, 1200),
                choose("Leave it alone and say so", "The grandmothers blow out their candles.")
                    .does(&[Mood(Of::Civic, 9), Legit(4), With("CHN", 4), Mood(Of::Security, -5)]).then("isle", 800, 1200),
            ]),
        step("isle", "Rocks, Goats, Flags", "flag",
            "There are islets in the East China Sea on which nobody lives except goats. Three capitals claim them. A storm has driven six foreign fishing crews ashore there, and in several cities people are buying flags who have never been fishing.",
            &[
                choose("Quietly send the crews home", "Dry clothes, hot noodles, a scheduled flight.")
                    .does(&[With("CHN", 6), Votes(-6), Heat(At::SouthChinaSea, -4)]),
                choose("Charge them with trespass", "The law applies to goats and sailors alike.")
                    .odds(48, Abroad, &[(Did("jpn_sent"), 12, "Washington remembers the tankers")], &[Votes(8), Now(Prestige, 4), With("CHN", -8)], &[With("CHN", -14), For(Income, -8, 500), Now(Tension, 2)]),
                choose("Share the fish and shelve the rocks", "Two navies, one herring quota.")
                    .pay(20, 0).odds(50, Abroad, &[(Likes("CHN", 10), 12, "Beijing is willing to talk")], &[With("CHN", 12), Now(Prestige, 4), Now(Tension, -3)], &[Votes(-5)]),
            ]),
    ]),
    chain("jpn_island", "An Island Without Oil", Nation("JPN"), &[Over(G::Years, 1)], &[
        step("tank", "Ninety-Nine Drops in a Hundred", "drop",
            "Of a hundred drops of oil burned in Japan, ninety-nine and a half came by ship, most of them through two straits that other people argue about. The energy ministry has laid out little toy tankers on a map. It is trying not to look as if it enjoyed that.",
            &[
                choose("More reactors, on every coast", "Clean, quiet, next to the sea, on a fault line. Every word of that is true.")
                    .pay(20, 30).does(&[Now(EnergyCapacity, 12), Mood(Of::Civic, -7)]).mark("jpn_reactors").then("wave", 900, 1600),
                choose("Buy shares in distant oilfields", "From Sakhalin to the Gulf, with a very good interpreter.")
                    .pay(10, 18).does(&[Now(EnergyCapacity, 6), With("RUS", 5), With("IRN", 5), With("SAU", 3)]).then("wave", 900, 1600),
                choose("Save more than anyone else on earth", "Heated seats go. The nation holds its breath.")
                    .pay(5, 8).odds(68, Home, &[], &[Now(EnergyCapacity, 7), Science(50), Mood(Of::Civic, 5)], &[Now(EnergyCapacity, 2), Now(Approval, -2)]).mark("jpn_thrift").then("wave", 900, 1600),
                choose("The tankers have always come", "They have. One does not say such things aloud, in this country.")
                    .does(&[Mood(Of::Business, 2), Now(EnergyCapacity, -3)]).then("wave", 900, 1600),
            ]),
        step("wave", "Stones on the Hillside", "waves",
            "On hillsides along the coast stand old stones: do not build below this point. Below that point stand a town, a school and a power station. A seismologist has found the sand of an old wave four kilometres inland. She has brought a jar of it.",
            &[
                choose("Raise the walls, move the pumps uphill", "Dear, ugly, and nobody will ever thank you. That is the best case.")
                    .pay(5, 18).does(&[Legit(3), Now(Administration, 1), Mood(Of::Professionals, 4)]).mark("jpn_walls").then("day", 500, 1200),
                choose("Evacuation drills in every school", "The children will know where to run. They will drag the grown-ups along.")
                    .pay(5, 2).does(&[Legit(2)]).mark("jpn_drills").then("day", 500, 1200),
                choose("Ask for a second opinion", "The jar is placed on a shelf.")
                    .does(&[Mood(Of::Business, 3)]).then("day", 500, 1200),
            ]),
        step("day", "The Sea Draws Back", "warning",
            "The ground shook for longer than anyone could hold a breath. Now everyone looks at the sea. It has drawn back, as it does, and in the harbour boats lie on ground that is never dry.",
            &[
                choose("Everyone to high ground. Everyone", "And every siren, on every hill.")
                    .odds(48, Desk, &[(Did("jpn_drills"), 25, "the children know the way"), (Did("jpn_walls"), 15, "the new walls buy ten minutes")], &[Legit(9), Now(Approval, 5), Now(Cash, -12), With("all", 1)], &[Legit(-6), Now(Cash, -25), Now(Approval, -4), Now(EnergyCapacity, -8)]),
                choose("Accept help from every neighbour", "Rescue dogs from Seoul, tents from Beijing, soup from everywhere.")
                    .pay(5, 0).does(&[Now(Cash, -15), With("CHN", 7), With("USA", 7), With("RUS", 5), Legit(4)]),
                choose("Rely on our own forces", "A hundred thousand soldiers with shovels, who have never been loved so much.")
                    .does(&[Now(Cash, -18), Mood(Of::Security, 9), Legit(2)]),
            ]).echo(&[(Did("jpn_reactors"), "At the power station on the coast the pumps have been put to the test for which they were built, or not built.")]),
    ]).driven(&[(Dear(Good::Oil, 112), 8), (Hot(At::Gulf, 50), 6)]),
    chain("jpn_cradle", "The Bell at Eight", Nation("JPN"), &[Over(G::Years, 9)], &[
        step("dolls", "A School Without Pupils", "house",
            "In a mountain village the caretaker still rings the school bell at eight. There have been no pupils for eleven years. The remaining neighbours have asked him to go on: they like to know that it is eight. Tourists come to hear it. No one stays.",
            &[
                choose("Make children affordable", "Nurseries, flats, fathers who leave the office before ten.")
                    .pay(10, 25).odds(50, Home, &[], &[People(Folk::Clerks, 9), Mood(Of::Civic, 6), For(PublicMood, 3, 1800)], &[People(Folk::Clerks, 3)]).then("nurse", 800, 1200),
                choose("Open the country to workers from abroad", "Nurses, welders, farmers. We shall call them trainees, says the ministry. For now.")
                    .pay(20, 0).does(&[For(Income, 14, 2200), Mood(Of::Business, 8), Votes(-7), Region("southeast_asia", 4)]).mark("jpn_open").then("nurse", 800, 1200),
                choose("Shrink with dignity", "Fewer people, more forest, a very tidy decline.")
                    .does(&[For(Income, -6, 1800), Legit(2), Mood(Of::Civic, 2)]).then("nurse", 800, 1200),
            ]),
        step("nurse", "The Cat That Blinks", "cpu",
            "In a care home in Nagoya a robot cat lies in the lap of a lady of ninety-six. It blinks when stroked. She knows quite well that it is a machine, she says. So is the minister, probably, and he never visits.",
            &[
                choose("Build machines that care", "And then sell them to every country that will grow old after us.")
                    .pay(5, 18).odds(62, Desk, &[(Over(G::Science, 30), 8, "the laboratories lead the field")], &[Plant(Good::Electronics, 2), Plant(Good::Machinery, 1), Science(80), Now(Prestige, 4)], &[Now(Cash, -5), People(Folk::Pensioners, -4)]),
                choose("Pay people who care properly", "The cat may stay.")
                    .pay(5, 22).does(&[People(Folk::Pensioners, 10), Mood(Of::Labour, 6), Votes(6)]),
                choose("Visit the lady", "Bring no cameras. Stay an hour.")
                    .does(&[Now(Approval, 2)]),
            ]).echo(&[(Did("jpn_open"), "The nurse who straightens her pillow comes from Hanoi, and has learned the local dialect to the delight of the whole floor.")]),
    ]),
    // ---- India -------------------------------------------------------------------
    chain("ind_monsoon", "The Monsoon Wager", Nation("IND"), &[], &[
        step("cloud", "The Whole Country Looks Up", "drop",
            "Six hundred million people live on fields, and most fields have no water but the sky's. The meteorologists forecast an average monsoon. An average monsoon, says the farm minister, is one in which a man drowns in water that is on average waist-deep.",
            &[
                choose("Dig wells and small dams everywhere", "A million ponds, dug by hand, for a daily wage.")
                    .pay(10, 20).does(&[Mood(Of::Farmers, 9), People(Folk::Precarious, 8), Now(FoodCapacity, 6)]).mark("ind_ponds").then("dry", 500, 900),
                choose("Free electricity for pumps", "The water table sinks and the votes rise.")
                    .does(&[Mood(Of::Farmers, 8), Votes(8), Now(EnergyCapacity, -5), Now(FoodCapacity, 3)]).mark("ind_pumps").then("dry", 500, 900),
                choose("Fill the granaries and hope", "There are sixty million tonnes there. There are also rats.")
                    .odds(60, Desk, &[], &[Now(FoodCapacity, 3)], &[Now(Cash, -6), Now(FoodCapacity, -2)]).then("dry", 500, 900),
            ]),
        step("dry", "The Moneylender's Notebook", "book",
            "The clouds were beautiful, high and empty. In the cotton districts farmers owe the moneylender more than the field is worth, and some have found only one way out. The widows' names arrive at your office in brown envelopes, district by district.",
            &[
                choose("Cancel the small farmers' debts", "All of them, in one night. The bankers will have a night of their own.")
                    .pay(10, 28).does(&[Mood(Of::Farmers, 13), Votes(12), Mood(Of::Business, -7), Legit(4)]).then("seed", 700, 1100),
                choose("Insurance against the sky", "If no rain falls, money does.")
                    .pay(10, 10).odds(55, Desk, &[(Did("ind_ponds"), 10, "the works have officials in every village")], &[Mood(Of::Farmers, 9), Now(Administration, 1)], &[Mood(Of::Farmers, -5), Legit(-3)]).then("seed", 700, 1100),
                choose("Compensate the widows", "It is little. It is also late. It is something.")
                    .pay(0, 3).does(&[Legit(-1), Mood(Of::Farmers, -3)]).then("seed", 700, 1100),
                choose("Agriculture is a matter for the states", "Correct. That is what the constitution says, to the widows.")
                    .does(&[Legit(-5), Mood(Of::Farmers, -8), Unrest(4)]).then("seed", 600, 1000),
            ]),
        step("seed", "A New Seed, an Old Quarrel", "flask",
            "A laboratory offers a cotton that poisons its own caterpillars. The yields are splendid. The seed must be bought anew every year. A botanist and a farmer with a mobile telephone have been shouting at each other on television for an hour, and they are both right.",
            &[
                choose("Approve it", "Twice the cotton, and a licence fee to a foreign address.")
                    .does(&[Now(FoodCapacity, 6), For(Income, 8, 1600), Mood(Of::Civic, -6), With("USA", 3)]),
                choose("Breed our own, and give it away", "The second Green Revolution, from public laboratories.")
                    .pay(5, 14).odds(54, Desk, &[(Over(G::Science, 20), 8, "the institutes are at their best")], &[Now(FoodCapacity, 11), Science(60), Now(Prestige, 5), Mood(Of::Farmers, 6)], &[Now(FoodCapacity, 2)]),
                choose("Ban it, for now", "The farmer with the telephone has bought it on the black market.")
                    .does(&[Mood(Of::Civic, 6), Mood(Of::Farmers, -4), Now(Administration, -1)]),
            ]).echo(&[(Did("ind_pumps"), "In Punjab the pumps now drill a hundred metres deep. The electricity is still free.")]),
    ]),
    chain("ind_grid", "The Wire on the Pole", Nation("IND"), &[], &[
        step("hook", "A Third Goes Missing", "lightning",
            "A third of the electricity disappears between power station and light bulb. Some of it seeps away. More of it leaves through hooks that people throw over the wire at dusk with the elegance of anglers. The largest hook belongs to a textile mill, the second largest to a member of parliament.",
            &[
                choose("Meters for everyone, including the member", "He has already telephoned. Twice.")
                    .pay(20, 8).odds(52, Desk, &[(Over(G::Approval, 55), 6, "people are on your side")], &[Now(EnergyCapacity, 9), Now(Cash, 12), Legit(4)], &[Unrest(6), Votes(-7)]).mark("ind_meters").then("dark", 600, 1000),
                choose("Build more power stations", "If the bucket leaks, pour faster.")
                    .pay(5, 25).does(&[Now(EnergyCapacity, 9), Plant(Good::Coal, 1), Mood(Of::Civic, -3)]).then("dark", 600, 1000),
                choose("Let sleeping hooks lie", "There is a vote in the spring. There is always a vote in the spring.")
                    .does(&[Votes(4), Now(EnergyCapacity, -4)]).then("dark", 600, 1000),
            ]),
        step("dark", "Stars over Delhi", "warning",
            "A little after four in the morning one switch failed, then a second, then eleven states. Trains stand between stations. Miners sit underground. In Delhi people have carried their beds onto the roofs and find, to their surprise, stars.",
            &[
                choose("One grid, one control room, one responsible person", "Finding the last of these will take longest.")
                    .pay(15, 15).odds(60, Desk, &[(Did("ind_meters"), 12, "for once we know who uses what")], &[Now(EnergyCapacity, 8), Now(Administration, 2)], &[Now(EnergyCapacity, 2), Now(Approval, -2)]).then("lamp", 700, 1100),
                choose("Fire three officials by breakfast", "They were asleep. So was everybody.")
                    .does(&[Now(Approval, 1), Mood(Of::CivilService, -7)]).then("lamp", 700, 1100),
                choose("Bring all the chief ministers into one room", "Twenty-eight of them, and one working air conditioner.")
                    .only(VOTE).pay(20, 0).odds(54, Circle, &[], &[Now(EnergyCapacity, 7), Now(LegislativeSupport, 6), Legit(3)], &[Votes(-5)]).then("lamp", 700, 1100),
                choose("Put the grid under military command", "The switches are now saluted.")
                    .only(CLOSED).does(&[Now(EnergyCapacity, 5), Mood(Of::Security, 5), Mood(Of::CivilService, -6), Legit(-2)]).then("lamp", 700, 1100),
                choose("Free the private operators", "Whoever brings light may charge for it.")
                    .pay(10, 0).does(&[Now(EnergyCapacity, 7), Mood(Of::Business, 7), People(Folk::Precarious, -5)]).then("lamp", 700, 1100),
            ]),
        step("lamp", "A Lamp on the Roof", "house",
            "Eighty thousand villages have no connection at all. A grandmother from Rajasthan has learned to solder solar lamps and has taught forty others. She does not read or write. Her circuit diagrams are coloured with nail varnish.",
            &[
                choose("Forty thousand grandmothers", "Give her a school, a workshop and as much nail varnish as she likes.")
                    .pay(5, 10).does(&[Now(EnergyCapacity, 5), People(Folk::Farmers, 9), Now(Prestige, 4), Legit(4)]),
                choose("Run a wire to every village", "The plan names the year of the last pole, with great confidence.")
                    .pay(5, 25).does(&[Now(EnergyCapacity, 6), People(Folk::Farmers, 8), Votes(8)]),
                choose("Give her a prize", "She asks whether it can be soldered.")
                    .does(&[Now(Approval, 1)]),
            ]),
    ]).driven(&[(Under(G::Energy, 95), 8)]),
    chain("ind_valley", "The Valley Between", Nation("IND"), &[Over(G::Years, 1), Peace], &[
        step("bus", "A Bus Across the Line", "path",
            "Kashmir is claimed by both India and Pakistan, and has been divided for half a century by a line along which soldiers know each other by their coughs. Someone proposes a bus. Families who live forty kilometres apart have not met since 1947.",
            &[
                choose("Send the bus", "Blankets, tears, sandwiches and forty secret agents on each side.")
                    .pay(20, 0).odds(62, Abroad, &[(Cool(At::Kashmir, 50), 10, "the line has been quiet")], &[Heat(At::Kashmir, -15), Land("PAK", 5, 4), Now(Prestige, 5), Legit(3)], &[Heat(At::Kashmir, 6), Votes(-6)]).mark("ind_bus").then("night", 500, 900),
                choose("First quiet, then buses", "The generals nod. They like the order of the words.")
                    .does(&[Mood(Of::Security, 5), Heat(At::Kashmir, 2)]).then("night", 500, 900),
                choose("Hold honest elections in the valley", "Really honest. The officials ask you to repeat that.")
                    .pay(20, 3).odds(55, Desk, &[], &[Legit(7), People(Folk::Minorities, 8), Heat(At::Kashmir, -8)], &[Unrest(5), Legit(-3)]).mark("ind_ballots").then("night", 500, 900),
            ]),
        step("night", "An Attack Before Dawn", "warning",
            "Men with rifles have attacked a barracks. The television knew the culprit before the ambulance arrived. The other government condemns the attack and denies all knowledge. Your chiefs of staff have three plans on the table. Each of them ends with a question mark.",
            &[
                choose("Hand over the evidence and wait", "To an international body, with fingerprints. It is a colder dish than the mob would like.")
                    .does(&[With("all", 2), Votes(-6), Mood(Of::Security, -5), Heat(At::Kashmir, -4), Now(Prestige, 3)]).then("glacier", 700, 1100),
                choose("Move the army to the border", "A whole winter in tents, and one enormous bill.")
                    .pay(0, 20).does(&[Now(Readiness, 8), Heat(At::Kashmir, 18), Now(Tension, 4), Votes(6)]).then("glacier", 700, 1100),
                choose("Pick up the red telephone", "It is green, as it happens. Your counterpart is awake too.")
                    .pay(15, 0).odds(54, Abroad, &[(Did("ind_bus"), 14, "the passengers write letters to both of you")], &[Heat(At::Kashmir, -14), Land("PAK", 4, 3), Now(Tension, -3)], &[Votes(-7), Heat(At::Kashmir, 4)]).then("glacier", 700, 1100),
            ]),
        step("glacier", "Six Thousand Metres", "mountains",
            "On a glacier at six thousand metres two armies have been watching each other for years. The frost kills more of them than the bullets. The colonel who commands there has written to you that his men have started leaving cigarettes for the others.",
            &[
                choose("Both come down together", "On the same day, photographed by both, with every tent accounted for.")
                    .pay(30, 0).odds(46, Abroad, &[(Did("ind_bus"), 10, "trust has grown"), (Cool(At::Kashmir, 45), 10, "nobody has shot for a long time")], &[Heat(At::Kashmir, -20), Now(Tension, -4), Now(Prestige, 8), Land("PAK", 6, 5)], &[Votes(-7), Mood(Of::Security, -6)]),
                choose("Better boots", "And a hot meal, and a helicopter that flies.")
                    .pay(0, 5).does(&[Mood(Of::Security, 7), Now(Readiness, 3)]),
                choose("Hold the ice", "It is ours, says the map. The other map says the same.")
                    .does(&[Votes(3), Heat(At::Kashmir, 3)]),
            ]).echo(&[(Did("ind_ballots"), "In the valley people queue to vote, some for you, some against you, all in the snow.")]),
    ]).driven(&[(Hot(At::Kashmir, 50), 10)]),
    chain("ind_shift", "The World's Night Shift", Nation("IND"), &[Over(G::Years, 2)], &[
        step("call", "My Name Is Kevin", "cpu",
            "In Bangalore forty thousand young people come to work at sunset, are called Kevin until dawn and explain to a gentleman in Ohio where his printer's switch is. They earn more than their fathers. The road to the office has been under construction since the days of their grandfathers.",
            &[
                choose("Finish the road, and lay cable", "A road with asphalt on the whole of it. A pilot project.")
                    .pay(5, 18).does(&[Plant(Good::Services, 2), For(Income, 12, 1800), Mood(Of::Business, 7)]).mark("ind_road").then("lab", 700, 1100),
                choose("Tax the new campuses", "They have fountains.")
                    .does(&[Now(Cash, 14), Mood(Of::Business, -8), Plant(Good::Services, -1)]).then("lab", 700, 1100),
                choose("Make the road an election promise", "It is the fourth time that this road has been promised. It has its own fan club.")
                    .only(VOTE).pay(0, 5).odds(45, Desk, &[], &[Votes(10), Plant(Good::Services, 1)], &[Votes(-8), Legit(-2)]).then("lab", 700, 1100),
                choose("Name a special zone, with its own rules", "Inside the fence the permits take a day. Outside, people measure the fence.")
                    .only(CLOSED).pay(10, 6).does(&[For(Income, 11, 1600), Mood(Of::Business, 6), Legit(-2)]).then("lab", 700, 1100),
                choose("Stay out of it", "The only industry the state never helped is the only one that is growing. There may be a connection.")
                    .does(&[For(Income, 6, 1400), Mood(Of::Professionals, 4)]).then("lab", 700, 1100),
            ]),
        step("lab", "Kevin Wants to Be a Boss", "briefcase",
            "The people who used to mend other people's programs have begun to write their own. A quarter of a million engineers graduate every year. The best thousand take the night flight to San Francisco with one suitcase and two degrees that you paid for.",
            &[
                choose("Laboratories worth staying for", "Salaries, freedom and a canteen that is open at three in the morning.")
                    .pay(10, 20).does(&[Science(110), Mood(Of::Professionals, 9), Plant(Good::Pharma, 1)]).mark("ind_labs").then("card", 800, 1200),
                choose("Let them go and stay in touch", "They will send money, ideas and grandchildren who correct your accent.")
                    .does(&[For(Income, 8, 1800), With("USA", 6), With("GBR", 3)]).then("card", 800, 1200),
                choose("A bond of five years for every graduate", "Try telling a twenty-two-year-old. In four languages.")
                    .does(&[Mood(Of::Professionals, -9), People(Folk::Students, -7), Now(Administration, 1)]).then("card", 700, 1100),
            ]),
        step("card", "Twelve Digits for a Billion People", "users",
            "An engineer proposes giving every Indian a number and a fingerprint. No official could then claim that the widow in Bihar does not exist. No one could be entirely invisible any more either. A lawyer asks who will hold the list.",
            &[
                choose("Do it, with a strict law", "The number opens a bank account, not a police file.")
                    .pay(20, 15).odds(62, Desk, &[(Did("ind_labs"), 10, "the people who can build it stayed at home")], &[Now(Administration, 5), People(Folk::Precarious, 8), Legit(3)], &[Mood(Of::Civic, -9), Now(Administration, 1), Legit(-3)]),
                choose("Do it, and let the police look too", "Efficient. The lawyer has started to write something down.")
                    .pay(5, 15).does(&[Now(Administration, 4), Mood(Of::Security, 7), Mood(Of::Civic, -11), Legit(-4)]),
                choose("Leave people alone", "The widow in Bihar still does not exist.")
                    .does(&[Mood(Of::Civic, 4), People(Folk::Precarious, -3)]),
            ]).echo(&[(Did("ind_road"), "The road is finished, by the way. People drive along it simply to believe it.")]),
    ]),
    chain("ind_cities", "Ten Million New Neighbours", Nation("IND"), &[Over(G::Years, 10)], &[
        step("tap", "The Tanker Comes at Four", "drop",
            "Every year ten million Indians move to a city. In a new quarter of Delhi the water tanker comes at four in the morning, sometimes. The women know the driver's horn, his moods and his price. The company that owns the tankers also owns two councillors.",
            &[
                choose("Pipes, sewers, toilets", "The least photographed revolution in the world.")
                    .pay(10, 28).does(&[People(Folk::Precarious, 11), For(PublicMood, 3, 1800), Legit(5)]).mark("ind_pipes").then("bench", 800, 1200),
                choose("A new city on a green field", "Glass, lakes and cycle paths. The buffaloes have not been informed.")
                    .pay(15, 30).odds(45, Desk, &[(Did("ind_meters"), 10, "utilities have learned to bill")], &[For(Income, 18, 2000), Now(Prestige, 6)], &[Now(Cash, -10), Mood(Of::Farmers, -7)]).then("bench", 800, 1200),
                choose("The cities will manage", "They always have. Ask the women at the tanker.")
                    .does(&[People(Folk::Precarious, -7), Unrest(4)]).then("bench", 700, 1100),
            ]),
        step("bench", "Two Million Applications for Three Hundred Posts", "people",
            "The railway has advertised three hundred jobs as track workers. Two million people have applied, among them doctors of philosophy. They sleep on the platform before the exam, on newspapers that report strong growth.",
            &[
                choose("Factories, not only call centres", "Shoes, telephones, buses: things one can drop on one's foot.")
                    .pay(20, 15).odds(55, Desk, &[(Over(G::Energy, 95), 10, "there is power to run them")], &[Plant(Good::Consumer, 3), Plant(Good::Electronics, 1), People(Folk::Precarious, 7)], &[Unrest(5), Now(Cash, -4)]),
                choose("A hundred days of guaranteed work", "For anyone who asks, on roads, ponds and schools.")
                    .pay(5, 25).does(&[People(Folk::Precarious, 10), Votes(9), Now(FoodCapacity, 3), Mood(Of::Business, -4)]),
                choose("Raise the age limit for the exam", "Hope is also a social programme, and the cheapest.")
                    .does(&[People(Folk::Students, -5), Votes(-3)]),
            ]).echo(&[(Did("ind_pipes"), "At least the platform has running water now. It is discussed with some pride.")]),
    ]),
    // ---- Myanmar -----------------------------------------------------------------
    chain("mmr_borders", "Ceasefire Country", Nation("MMR"), &[], &[
        step("jade", "Peace with a Price List", "handshake",
            "In the hills around the country's edge seventeen armed groups have signed ceasefires. They keep their guns, their checkpoints and their trade in jade and timber. A peace, says the Council's secretary, of the kind one can lease.",
            &[
                choose("Turn the truces into a real settlement", "Schools in their own languages, a share of the jade and a seat at the table.")
                    .pay(25, 6).odds(44, Home, &[], &[Unrest(-8), Legit(8), People(Folk::Minorities, 12), Now(Prestige, 5)], &[Loyal(-6), Unrest(3)]).mark("mmr_pact").then("road", 600, 1000),
                choose("Everyone keeps what he has", "The colonels too. Particularly the colonels.")
                    .does(&[For(Income, 10, 1200), Loyal(5), Legit(-3)]).then("road", 600, 1000),
                choose("Demand the rifles", "One valley at a time, beginning with the smallest.")
                    .does(&[Unrest(8), Now(Army, 2), People(Folk::Minorities, -10), Infamy(4), Mood(Of::Security, 6)]).mark("mmr_rifles").then("road", 500, 900),
            ]),
        step("road", "The Poppy and the Pineapple", "path",
            "On the slopes grow poppies because a poppy survives any road, even none. An agronomist has succeeded with pineapples. They are excellent. They rot on the third day, four days from the nearest market.",
            &[
                choose("Build the road", "Then come the pineapples, the teachers and, unfortunately, the tax office.")
                    .pay(5, 22).does(&[Now(FoodCapacity, 6), People(Folk::Minorities, 8), With("CHN", 4), Unrest(-3)]).mark("mmr_road").then("river", 700, 1100),
                choose("Burn the poppies", "A fine photograph for foreign visitors, and a hungry winter behind the hill.")
                    .does(&[With("USA", 5), With("CHN", 3), People(Folk::Minorities, -9), Unrest(5)]).then("river", 700, 1100),
                choose("Let each valley elect a road committee", "They quarrel for a month and then dig.")
                    .only(VOTE).pay(8, 6).does(&[People(Folk::Minorities, 9), Votes(3), Now(FoodCapacity, 3)]).then("river", 700, 1100),
                choose("Give the road to a colonel as his last command", "It is finished in record time. It leads to his house, and then on.")
                    .only(CLOSED).pay(0, 10).does(&[Loyal(5), Now(FoodCapacity, 4), Now(Administration, -1)]).then("river", 700, 1100),
                choose("Tax the trucks, do not look inside", "The army has to live on something.")
                    .does(&[For(Income, 14, 1000), Infamy(4), With("USA", -5), Loyal(4)]).then("river", 700, 1100),
            ]),
        step("river", "A Dam for Somebody Else's Lamps", "waves",
            "A Chinese consortium wants to dam a river in the northern hills. Nine tenths of the electricity would leave the country, and what arrives in return is money. In the village that would lie under water, an old woman has tied a ribbon to the surveyors' pole.",
            &[
                choose("Sign", "Five billion dollars is a language of its own.")
                    .pay(10, 0).does(&[Now(Cash, 60), With("CHN", 9), Unrest(8), People(Folk::Minorities, -8), Legit(-4)]),
                choose("Smaller dams, for our own villages", "The lamp first. Then the export.")
                    .pay(10, 18).odds(56, Desk, &[(Did("mmr_road"), 10, "one can actually reach the site")], &[Now(EnergyCapacity, 11), Legit(5)], &[Now(EnergyCapacity, 3)]),
                choose("Leave the ribbon", "Beijing receives a very polite letter about ribbons.")
                    .does(&[With("CHN", -7), Legit(6), People(Folk::Minorities, 6)]),
            ]).echo(&[
                (Did("mmr_pact"), "The delegates from the hills have a seat at this table now, and they have brought maps."),
                (Did("mmr_rifles"), "In the hills hardly anyone answers your letters any more."),
            ]),
    ]),
    chain("mmr_campus", "The Closed Campus", Nation("MMR"), &[], &[
        step("grass", "Grass on the Lecture Hall Steps", "graduation",
            "The universities have been shut for most of the last decade, because students tend to assemble. An entire class has been waiting years for its final exam. The gardener at Yangon University keeps the lawn short. Someone, he says, will come back.",
            &[
                choose("Open them all", "With a library, a union and noise.")
                    .pay(10, 5).does(&[People(Folk::Students, 12), Mood(Of::Civic, 8), Loyal(-6), Science(40), With("all", 1)]).mark("mmr_open").then("exam", 500, 900),
                choose("Open them far outside the city", "Beautiful buildings. The last bus leaves at three.")
                    .pay(0, 10).does(&[People(Folk::Students, 3), Loyal(2)]).then("exam", 500, 900),
                choose("Distance learning", "The lecture arrives by post. So does the silence.")
                    .does(&[People(Folk::Students, -8), Loyal(4), Mood(Of::Professionals, -5)]).then("exam", 500, 900),
            ]),
        step("exam", "Lamps Around the Pagoda", "fist",
            "The price of rice has doubled in a month. First the porters at the market put down their loads, then the teachers closed their books, and now thousands of people sit around the great pagoda with oil lamps, monks and dockers side by side. Nobody shouts. That is what frightens the Council.",
            &[
                choose("Take back the price rise", "And say, for the first time in anyone's memory, that it was a mistake.")
                    .pay(0, 10).does(&[Unrest(-9), Legit(5), Loyal(-4), Mood(Of::Faith, 7)]).then("paper", 700, 1100),
                choose("Go and kneel before the abbot", "A general on his knees. The film is out of focus because the cameraman is crying.")
                    .odds(50, Home, &[(Did("mmr_open"), 8, "the students speak up for calm")], &[Unrest(-12), Legit(8), Mood(Of::Faith, 10)], &[Loyal(-9), Unrest(3)]).then("paper", 700, 1100),
                choose("Debate it in parliament until the lamps burn out", "For once nobody is asleep in the back row.")
                    .only(VOTE).pay(10, 0).does(&[Legit(5), Votes(4), Unrest(-4)]).then("paper", 700, 1100),
                choose("Send the ministers out to sit with them", "They bring no guards. Two of them bring rice.")
                    .only(CLOSED).pay(5, 3).odds(58, Home, &[], &[Unrest(-9), Legit(6)], &[Loyal(-6)]).then("paper", 700, 1100),
                choose("Clear the streets", "It will be quiet. It was quiet in 1988, too.")
                    .does(&[Unrest(-4), Legit(-9), Mood(Of::Faith, -14), Infamy(10), With("all", -4), Loyal(4), Sanction("USA")]).mark("mmr_cleared").then("paper", 700, 1100),
            ]),
        step("paper", "Page Four", "newspaper",
            "The censor, a tired man with a degree in literature, reports that he can no longer keep up. For every sentence he deletes, two appear in a teashop. He proposes an experiment: one week without him.",
            &[
                choose("One week. Then another", "He is sleeping for the first time in twenty years.")
                    .pay(15, 0).does(&[Mood(Of::Civic, 11), Legit(6), Loyal(-6), With("USA", 6), With("GBR", 6), Relief("USA")]),
                choose("Free page four", "Football, recipes and a surprisingly brave gardening column.")
                    .does(&[Mood(Of::Civic, 3), Legit(1)]),
                choose("Hire a second censor", "He has a degree in literature as well. They exchange novels.")
                    .does(&[Loyal(4), Mood(Of::Civic, -6)]),
            ]).echo(&[(Did("mmr_cleared"), "Nobody mentions the night of the lamps. In the teashops there is a silence where they would be mentioned.")]),
    ]),
    chain("mmr_gas", "Two Neighbours, One Pipe", Nation("MMR"), &[Over(G::Years, 1)], &[
        step("find", "Flame on the Horizon", "fire",
            "Off the Arakan coast a drilling ship has found gas, a great deal of it. India's ambassador has asked for an appointment at nine, China's at a quarter past eight.",
            &[
                choose("Sell to China", "It pays quickly, asks nothing and remembers everything.")
                    .does(&[For(Income, 28, 1800), With("CHN", 10), With("IND", -6)]).mark("mmr_china").then("money", 700, 1100),
                choose("Sell to India", "It pays slowly, asks a great deal and builds a port on top.")
                    .pay(10, 0).odds(60, Desk, &[(Likes("IND", 10), 10, "Delhi is keen")], &[For(Income, 24, 1800), With("IND", 10), With("CHN", -5)], &[For(Income, 8, 1200), With("CHN", -5)]).then("money", 800, 1200),
                choose("Light our own lamps first", "Only one household in six has electricity. It would be an odd thing to export.")
                    .pay(5, 30).does(&[Now(EnergyCapacity, 14), Legit(6), People(Folk::Farmers, 6)]).mark("mmr_lamps").then("money", 800, 1200),
            ]),
        step("money", "Two Exchange Rates", "coins",
            "The gas money is booked at the official rate, six kyat to the dollar. On the street it is many times that. The difference between the two numbers is a new quarter with very large villas. Your finance officer has marked the villas on a plan. He is twenty-nine and seems to trust you.",
            &[
                choose("One rate, one treasury", "The colonels in the villas learn it from the newspaper.")
                    .pay(20, 0).does(&[For(Income, 26, 2000), Loyal(-11), Legit(6), Now(Administration, 3)]).mark("mmr_rate").then("fish", 800, 1200),
                choose("Schools and clinics out of the difference", "The villas stay. No more are built.")
                    .odds(52, Circle, &[], &[People(Folk::Farmers, 8), Legit(4), Loyal(-3)], &[Loyal(-6)]).then("fish", 800, 1200),
                choose("Transfer the officer", "To the border. He takes the plan with him.")
                    .does(&[Loyal(7), Legit(-5), Now(Administration, -2)]).then("fish", 700, 1100),
            ]),
        step("fish", "What Stays on the Beach", "anchor",
            "The pipeline comes ashore at a fishing village. The fishermen may no longer sail where the pipe lies, and the promised school consists of a sign: here a school will stand. A monk has put a blackboard under the sign and begun.",
            &[
                choose("A share of every cubic metre for the coast", "Written into the contract, in both languages.")
                    .pay(10, 8).does(&[People(Folk::Minorities, 9), Unrest(-4), Now(Prestige, 3)]),
                choose("Build the school around the monk", "He refuses to stop teaching for the duration of the works.")
                    .pay(0, 3).does(&[Science(20), Mood(Of::Faith, 6), Now(Approval, 2)]),
                choose("Fence off the beach", "The sign is on the inside now.")
                    .does(&[Unrest(4), Mood(Of::Security, 4), People(Folk::Minorities, -6)]),
            ]).echo(&[(Did("mmr_lamps"), "At night the coast is lit for the first time. The fish find it confusing.")]),
    ]),
    chain("mmr_suits", "Soldiers in Suits", Nation("MMR"), &[Over(G::Years, 7)], &[
        step("tailor", "The Tailor Is Fully Booked", "crown",
            "The tailor on Pansodan Street has received an order for forty civilian suits in uniform sizes. The Council is debating whether a country can be led out of barracks without the barracks noticing. A constitution is ready. It has a hundred and ninety-four guarantees for the authors.",
            &[
                choose("A free vote, and whoever wins, wins", "The tailor asks whether he should alter the suits.")
                    .pay(30, 5).odds(55, Home, &[(Did("mmr_open"), 8, "the students believe you"), (Did("mmr_cleared"), -15, "nobody has forgotten the night of the lamps")], &[Legit(13), With("all", 4), Loyal(-9), Mood(Of::Civic, 12)], &[Loyal(-12), Unrest(6)]).mark("mmr_vote").then("seat", 700, 1100),
                choose("A vote with some of the seats already taken", "Democracy, with a supervised play area.")
                    .pay(10, 5).does(&[Legit(4), With("all", 1), Loyal(2), Mood(Of::Civic, -2)]).then("seat", 700, 1100),
                choose("Cancel the suits", "Khaki suits everyone.")
                    .does(&[Loyal(7), Legit(-6), Mood(Of::Civic, -7)]).then("seat", 700, 1100),
            ]),
        step("seat", "The Hotel Lobby", "buildings",
            "The hotel lobbies are full of foreigners with business cards. They want to sell telephones, buy beaches and know whom to talk to. In the villages a SIM card still costs as much as a cow. The cow, a farmer remarks, gives milk.",
            &[
                choose("Telephones for everyone, by open tender", "Two foreign companies, eleven thousand masts, no cousins.")
                    .pay(10, 5).odds(66, Desk, &[(Did("mmr_rate"), 14, "one rate and honest books")], &[For(Income, 34, 1800), People(Folk::Farmers, 9), Science(40)], &[Now(Cash, 10), Mood(Of::Business, -5)]),
                choose("Partners from the neighbourhood only", "They know the rules, because they were present when these were made.")
                    .does(&[For(Income, 18, 1200), Region("southeast_asia", 3), With("CHN", 4)]),
                choose("Slowly, slowly", "The country has just got up.")
                    .does(&[Loyal(3), Legit(1)]),
            ]).echo(&[(Did("mmr_vote"), "Half the new members of parliament have been in prison. They compare cells, and then the menus.")]),
    ]),
    // ---- North Korea -------------------------------------------------------------
    chain("prk_harvest", "After the Hunger", Nation("PRK"), &[], &[
        step("bowl", "The Height of Seven-Year-Olds", "grains",
            "The worst years are over, says the Central Committee. A doctor from the north-east says it more softly, and with a measuring tape: the seven-year-olds of her district are a head shorter than their parents were. She has written the number very small on the back of a label.",
            &[
                choose("Admit foreign food and foreign inspectors", "They will want to see where the sacks go.")
                    .pay(10, 0).does(&[Now(FoodCapacity, 9), With("USA", 5), With("JPN", 4), Loyal(-5), People(Folk::Farmers, 6)]).mark("prk_aid").then("plot", 500, 900),
                choose("Only from friends who do not ask", "Beijing sends maize and a look.")
                    .odds(65, Abroad, &[(Likes("CHN", 20), 12, "the friendship is in good repair")], &[Now(FoodCapacity, 6), With("CHN", 3)], &[Now(FoodCapacity, 1), People(Folk::Farmers, -5)]).then("plot", 500, 900),
                choose("Rice from the army's stores", "Ten percent. The marshals count every grain.")
                    .does(&[Now(FoodCapacity, 4), Mood(Of::Security, -9), Loyal(-6), Legit(6)]).then("plot", 500, 900),
                choose("Another campaign: two meals a day", "It has a song.")
                    .does(&[Loyal(3), People(Folk::Farmers, -7), Legit(-4)]).then("plot", 500, 900),
            ]),
        step("plot", "Thirty Square Metres", "tractor",
            "Behind the farmhouses lie the private plots, thirty square metres each. They grow three times as much as the collective field beside them. Ideologically this is a riddle. Agriculturally it is not.",
            &[
                choose("Let families farm the field themselves", "They keep a third. One does not call it a reform. One calls it a management method.")
                    .pay(15, 0).odds(62, Home, &[], &[Now(FoodCapacity, 12), Mood(Of::Farmers, 11), Loyal(-4)], &[Now(FoodCapacity, 4), Loyal(-6)]).mark("prk_family").then("flood", 700, 1100),
                choose("Fertiliser and tractors for the collectives", "The tractor factory reports 140 percent. It would be good to see one.")
                    .pay(5, 25).does(&[Now(FoodCapacity, 6), Plant(Good::Chemicals, 1), Loyal(2)]).then("flood", 700, 1100),
                choose("Reduce the plots to twenty", "Order is restored. The radishes are not.")
                    .does(&[Loyal(5), Now(FoodCapacity, -4), Mood(Of::Farmers, -9)]).then("flood", 700, 1100),
            ]),
        step("flood", "Bare Hills", "mountains",
            "In the cold years people cut the trees. Now, when it rains, the hills come down into the valley and take the fields along. A forester shows you a seedling in a tin can. He has planted four thousand of them, on his Sundays.",
            &[
                choose("A billion trees", "Schoolchildren, soldiers and one happy forester.")
                    .pay(10, 8).does(&[Now(FoodCapacity, 6), Legit(5), Now(Approval, 2)]),
                choose("Coal for the villages, so they leave the trees", "Nobody fells a pine with a warm stove.")
                    .pay(0, 14).odds(64, Desk, &[(Did("prk_family"), 8, "families look after what is theirs")], &[Now(FoodCapacity, 5), Now(EnergyCapacity, 4), People(Folk::Farmers, 6)], &[Now(EnergyCapacity, 1)]),
                choose("Give the forester a medal", "He plants it by mistake. Nothing grows.")
                    .does(&[Now(Approval, 1), Loyal(1)]),
            ]).echo(&[(Did("prk_aid"), "The empty grain sacks with foreign lettering have become the most durable schoolbags in the country.")]),
    ]).driven(&[(Under(G::Food, 90), 12)]),
    chain("prk_market", "The Market Behind the Station", Nation("PRK"), &[], &[
        step("tofu", "The Woman with the Tofu", "package",
            "When the rations stopped, the women started to sell things: tofu, buttons, a grandfather's coat. Now there is a market behind every railway station. It is forbidden, and has opening hours. The policeman buys his cigarettes there.",
            &[
                choose("Legalise it and collect a stall fee", "A roof, numbered pitches, a broom.")
                    .does(&[For(Income, 24, 1800), People(Folk::Precarious, 9), Loyal(-5), Mood(Of::Business, 9)]).mark("prk_stalls").then("notes", 700, 1100),
                choose("Tolerate it", "One can be blind in one eye. It is cheaper than blind in both.")
                    .does(&[For(Income, 10, 1400), Now(Administration, -1)]).then("notes", 700, 1100),
                choose("Let the traders elect a market council", "The woman with the tofu wins by a landslide.")
                    .only(VOTE).pay(5, 0).does(&[For(Income, 18, 1600), Votes(5), People(Folk::Precarious, 7)]).then("notes", 700, 1100),
                choose("Tax it quietly through the women's union", "Everybody pays. Nobody has seen anything.")
                    .only(CLOSED).pay(5, 0).does(&[For(Income, 16, 1600), Loyal(3), Legit(-2)]).then("notes", 700, 1100),
                choose("Only women over fifty may sell", "By noon the average age has risen remarkably. So have the prices.")
                    .does(&[Loyal(4), People(Folk::Precarious, -5), Now(Approval, -2)]).then("notes", 700, 1100),
            ]),
        step("notes", "New Banknotes", "coins",
            "Some traders are richer than a colonel now. The planning commission proposes new banknotes in new colours, and a limit on how many old ones may be exchanged. It would be a good trick. It works exactly once.",
            &[
                choose("Do it", "The savings of a decade, papered over on a wall.")
                    .does(&[Loyal(4), Unrest(11), Legit(-9), For(Income, -12, 900), Mood(Of::Business, -14)]).then("king", 800, 1200),
                choose("A tax, announced in advance", "Announced! The commission has to look up the word.")
                    .pay(10, 0).odds(58, Desk, &[(Did("prk_stalls"), 14, "the stalls are already on a list")], &[Now(Cash, 30), Now(Administration, 2)], &[Mood(Of::Business, -6), Unrest(3)]).then("king", 800, 1200),
                choose("Leave the money alone", "The commission sulks. The tofu stays affordable.")
                    .does(&[Loyal(-2), Now(Approval, 1), Mood(Of::Business, 4)]).then("king", 800, 1200),
            ]),
        step("king", "Partners in Business", "handshake",
            "A bus company belongs to the transport ministry on paper, and to a former tofu seller in fact. Her buses are punctual. Three marshals would like to invest, and one would like to arrest her. One of the three is the same man.",
            &[
                choose("Protect her by law", "Whoever pays taxes may own a bus.")
                    .pay(20, 0).does(&[For(Income, 26, 1800), Mood(Of::Business, 11), Loyal(-6), Legit(5)]),
                choose("Let the army be her partner", "Half the profit for a great deal of protection, chiefly from the partner.")
                    .does(&[Loyal(7), Mood(Of::Security, 7), For(Income, 8, 1200), Mood(Of::Business, -4)]),
                choose("Nationalise the buses", "They are now late in accordance with the plan.")
                    .does(&[Loyal(3), Mood(Of::Business, -10), Now(Approval, -2)]),
            ]),
    ]),
    chain("prk_zone", "The Zone at the Border", Nation("PRK"), &[Over(G::Years, 1), Peace], &[
        step("fence", "A Gate in the Fence", "factory",
            "The South proposes a factory park just north of the line: its machines, your workers, shoes and saucepans for both. Two armoured divisions would have to move aside for it. The marshals speak of the best tank country on the peninsula. The planners speak of saucepans.",
            &[
                choose("Move the divisions", "Where there were minefields there is a canteen.")
                    .pay(15, 0).does(&[For(Income, 38, 1500), Land("KOR", 8, 3), Heat(At::Korea, -14), Mood(Of::Security, -9), Loyal(-3)]).mark("prk_zone").then("pie", 600, 1000),
                choose("A small one, with a high fence", "Five hundred workers. The fence employs four hundred more.")
                    .does(&[For(Income, 15, 1500), Land("KOR", 4, 1), Heat(At::Korea, -5)]).mark("prk_zone").then("pie", 600, 1000),
                choose("Refuse", "The tanks stay where they are. They have been waiting for fuel for two years.")
                    .does(&[Mood(Of::Security, 6), Loyal(4), Heat(At::Korea, 4)]).then("aunt", 700, 1100),
            ]),
        step("pie", "The Currency Is Chocolate", "heart",
            "The southern managers give every worker a chocolate cake at the afternoon break. Nobody eats it. On the market it is worth a kilo of rice, and it is now traded as far as the Chinese border. The ideology department asks for guidance on the cake.",
            &[
                choose("Allow the cake", "An army marches on its stomach. So does everyone else.")
                    .does(&[Now(Approval, 4), Loyal(-4), Land("KOR", 4, 1), People(Folk::Workers, 7)]).then("aunt", 600, 1000),
                choose("Replace it with a sausage of our own", "It is roughly the same weight.")
                    .pay(0, 3).does(&[Loyal(2), Now(Approval, 1)]).then("aunt", 600, 1000),
                choose("Close the zone for a month", "So that they know who has the key. So do the customers.")
                    .odds(35, Abroad, &[], &[Now(Cash, 25), Loyal(5)], &[For(Income, -28, 800), Land("KOR", -8, -2), Heat(At::Korea, 8), Trust("CHN", -5)]).then("aunt", 600, 1000),
            ]),
        step("aunt", "Two Hours in a Hotel", "envelope",
            "The lists for the family meetings are ready. A man of ninety-one will see his sister, whom he last saw when she was six and he told her he would be back by evening. They will have two hours, with translators for dialects that have drifted apart.",
            &[
                choose("Let them write to each other afterwards", "Letters, every month, unopened or almost.")
                    .pay(15, 0).odds(60, Home, &[(Did("prk_zone"), 12, "the zone has shown that contact can be managed")], &[Land("KOR", 10, 3), Legit(8), Heat(At::Korea, -10), Now(Prestige, 6)], &[Loyal(-7)]),
                choose("Two hours, as agreed", "The buses keep their engines running.")
                    .does(&[Land("KOR", 4, 1), Now(Prestige, 2), Heat(At::Korea, -3)]),
                choose("Postpone it until the manoeuvres are over", "He is ninety-one.")
                    .does(&[Land("KOR", -6, 0), Loyal(3), Legit(-3), Heat(At::Korea, 3)]),
            ]),
    ]),
    chain("prk_radio", "The Dial That Turns", Nation("PRK"), &[Over(G::Years, 7)], &[
        step("solder", "A Radio with a Broken Seal", "music",
            "Every radio leaves the factory with its dial soldered in place. In the border towns there is a man who can loosen it for the price of a chicken. By now, the security service estimates, one household in five knows how a certain southern television series ends.",
            &[
                choose("Make better programmes", "The Propaganda Department asks what is wrong with the present ones. It takes an evening to answer.")
                    .pay(10, 5).odds(50, Desk, &[], &[Now(Approval, 5), Legit(5), Loyal(2)], &[Loyal(-3)]).then("phone", 700, 1100),
                choose("Amnesty for every radio handed in", "They hand in the broken ones.")
                    .does(&[Unrest(-3), Mood(Of::Security, -3), Legit(2)]).mark("prk_mild").then("phone", 700, 1100),
                choose("Search the houses", "The man with the soldering iron has moved. He now does the dials of the searchers.")
                    .does(&[Loyal(5), Legit(-7), People(Folk::Clerks, -8), Unrest(4)]).then("phone", 700, 1100),
            ]),
        step("phone", "Three Million Telephones", "cpu",
            "A foreign company would build a mobile network, for calls inside the country only. Couples could arrange to meet. Farmers could ask what cabbage costs in the next town. Everyone could, says the security service, ask everything.",
            &[
                choose("Build it", "The first call goes to a mother in Hamhung. She thinks somebody has died.")
                    .pay(5, 8).does(&[For(Income, 24, 1800), People(Folk::Clerks, 9), Loyal(-6), Science(30)]).mark("prk_phones").then("youth", 800, 1200),
                choose("Only for officials", "They call each other to ask whether it works.")
                    .pay(0, 3).does(&[Loyal(5), Now(Administration, 2)]).then("youth", 800, 1200),
                choose("Ask a court who may listen in", "The judge asks for a week, and for a telephone.")
                    .only(VOTE).pay(10, 5).does(&[Mood(Of::Civic, 9), Legit(5), For(Income, 14, 1600)]).then("youth", 800, 1200),
                choose("Build it, with a second line for the security service", "The connection is excellent. There is a faint sound of breathing.")
                    .only(CLOSED).pay(0, 8).does(&[For(Income, 18, 1600), For(Covert, 10, 1500), Legit(-4), Loyal(3)]).then("youth", 800, 1200),
                choose("Decline", "One can always write.")
                    .does(&[Loyal(2), People(Folk::Clerks, -4)]).then("youth", 800, 1200),
            ]),
        step("youth", "Born After the Hunger", "graduation",
            "Those who come of age now have never received a full ration, and so owe nobody thanks for one. They trade, they dance to things they should not know, and they salute perfectly. It is the perfection that worries the old marshal.",
            &[
                choose("Give them something to do", "A skating rink, a school of engineering, a career that does not begin with a grandfather.")
                    .pay(5, 25).odds(60, Desk, &[(Did("prk_phones"), 10, "for once you hear what they want")], &[People(Folk::Students, 11), Science(60), Legit(6)], &[People(Folk::Students, 2)]),
                choose("Let a thousand of them study abroad", "In Beijing, Hanoi and Kuala Lumpur, in pairs.")
                    .pay(10, 5).does(&[Science(70), With("CHN", 5), Loyal(-5), Heir(5)]),
                choose("Three more years of service", "By then they will be twenty-nine, and salute even better.")
                    .does(&[Now(Army, 3), Loyal(3), People(Folk::Students, -9)]),
            ]).echo(&[(Did("prk_mild"), "They still tell the story of the radio amnesty. It is, among the young, one of the good stories.")]),
    ]),
];
