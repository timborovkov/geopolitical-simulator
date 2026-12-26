//! South Korea.
//!
//! Background around 1 January 2000: an armistice of 1953 and no peace; hundreds of
//! thousands of families divided by the line; shots at the sea boundary in the west in
//! June 1999; the second largest of the family conglomerates bankrupt since November
//! 1999; presidents who may serve one term of five years; and children who study until
//! late in the evening. The rest is fiction.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("kor_table", "Talks with the North", Nation("KOR"), &[], &[
        step("mic", "A Signal at Panmunjom", "handshake",
            "After hundreds of formal meetings on the armistice line, a northern colonel has asked in private how a president might be invited to Pyongyang. He then asked for the remark to be left out of the record. It could be the first step towards a summit.",
            &[
                choose("Accept at once", "Prepare a visit to Pyongyang with an offer of aid.")
                    .pay(20, 14).odds(58, Abroad, &[(Likes("PRK", -20), 12, "Pyongyang has been less hostile lately"), (Hot(At::Korea, 60), -14, "high tension on the line")], &[With("PRK", 16), Heat(At::Korea, -16), Now(Prestige, 8)], &[Now(Approval, -4), Mood(Of::Security, -5)]).mark("kor_flew").then("list", 300, 600),
                choose("Ask for family reunions first", "Test the North's intentions with a humanitarian request.")
                    .does(&[With("PRK", 5), Heat(At::Korea, -5), Mood(Of::Security, 2)]).then("list", 300, 600),
                choose("Ignore the remark", "Take no risk and report the matter to the military command only.")
                    .does(&[Mood(Of::Security, 5), With("PRK", -5), Legit(-3)]).mark("kor_struck").then("list", 300, 600),
            ]),
        step("list", "Separated Families", "envelope",
            "Seventy thousand people have applied to see relatives in the North, but each reunion has only a hundred places. Many applicants are over eighty, and some die every day while waiting. Families ask for a faster and more reliable arrangement.",
            &[
                choose("Propose a permanent centre", "Ask the North to allow regular meetings in a building near the border.")
                    .pay(25, 12).odds(48, Abroad, &[(Did("kor_flew"), 14, "earlier talks in Pyongyang"), (Did("kor_struck"), -12, "the colonel's signal was ignored")], &[With("PRK", 10), Heat(At::Korea, -12), Legit(6), People(Folk::Pensioners, 10)], &[With("PRK", -4), Now(Approval, -3)]).mark("kor_house").then("line", 700, 1100),
                choose("Let the oldest go first", "Replace the lottery with places for those who have the least time left.")
                    .does(&[People(Folk::Pensioners, 6), Now(Approval, 2), Mood(Of::Professionals, -5)]).then("line", 700, 1100),
                choose("Exchange video messages", "Reach many more families, although they cannot meet in person.")
                    .pay(0, 8).does(&[People(Folk::Pensioners, 5), Science(20), With("PRK", 2)]).then("line", 700, 1100),
            ]),
        step("line", "Railway Through the Border Zone", "path",
            "No one has lived in the demilitarised zone for fifty years. Engineers say that two kilometres of track would reconnect the railways of North and South. The work requires mine clearance and the consent of both armies.",
            &[
                choose("Reconnect the railway", "Open a trade route to China and Russia through the North.")
                    .pay(20, 26).odds(46, Abroad, &[(Did("kor_house"), 14, "the meeting centre works well"), (Cool(At::Korea, 45), 10, "calm along the armistice line")], &[For(Income, 18, 1500), With("PRK", 12), Heat(At::Korea, -14), With("RUS", 5)], &[Now(Cash, -8), Mood(Of::Security, -7)]),
                choose("Make the zone a nature reserve", "Protect rare animals and avoid a dispute with the military.")
                    .does(&[Now(Prestige, 3), Mood(Of::Civic, 4), Mood(Of::Business, -4)]),
                choose("Strengthen the border fence", "Install new cameras and barriers instead of a railway.")
                    .pay(0, 12).does(&[Mood(Of::Security, 7), Now(Readiness, 5), With("PRK", -6), Heat(At::Korea, 5)]),
            ]).echo(&[(Did("kor_flew"), "The engineers point to the summit in Pyongyang as proof that agreement is possible."), (Did("kor_struck"), "The northern colonel has been promoted but no longer attends the meetings.")]),
    ]),
    chain("kor_keys", "The Conglomerate Crisis", Nation("KOR"), &[], &[
        step("chairman", "A Giant Close to Collapse", "briefcase",
            "One of the country's largest groups cannot repay its debts, and auditors have found false accounts. Its chairman has gone abroad. Four hundred thousand jobs depend on its car works, shipyards and hotels.",
            &[
                choose("Break up the group", "Sell its companies one by one, which saves the healthy parts and costs many jobs.")
                    .pay(20, 0).does(&[For(Income, 14, 1500), Mood(Of::Labour, -9), Mood(Of::Business, -5), Unrest(5), Legit(5)]).mark("kor_broken").then("gate", 200, 420),
                choose("Grant a final rescue loan", "Jobs are safe for now, and the state banks carry the risk.")
                    .pay(0, 38).does(&[Mood(Of::Business, 7), Mood(Of::Labour, 5), Legit(-6), For(Income, -6, 900)]).mark("kor_loan").then("gate", 200, 420),
                choose("Leave it to the courts", "Bankruptcy proceedings begin without political interference.")
                    .does(&[Legit(2), Now(Approval, -3), Unrest(3)]).then("gate", 200, 420),
            ]),
        step("gate", "Occupation of the Car Plant", "fist",
            "The car works has dismissed seventeen hundred workers. Many of them have occupied the factory and barricaded the gates. The police are preparing to clear the site, and the union asks for talks.",
            &[
                choose("Negotiate with the union", "Meet the workers in the plant and withdraw some of the dismissals.")
                    .pay(20, 8).odds(56, Home, &[(Happy(Of::Labour, 50), 12, "the unions still trust the ministry")], &[Unrest(-10), Mood(Of::Labour, 10), Legit(6)], &[Unrest(4), Mood(Of::Business, -5)]).mark("kor_soup").then("museum", 700, 1200),
                choose("Pay for retraining", "Offer two years' wages and courses in modern production.")
                    .pay(0, 24).does(&[Unrest(-7), Mood(Of::Labour, 3), People(Folk::Workers, 6), Plant(Good::Vehicles, 1)]).then("museum", 700, 1200),
                choose("Send in the riot police", "The plant is cleared, and pictures of the violence shock voters.")
                    .only(VOTE).does(&[Unrest(8), Mood(Of::Labour, -12), Mood(Of::Business, 6), Now(Approval, -5), Votes(-12)]).mark("kor_dawn").then("museum", 700, 1200),
                choose("Declare martial law at the plant", "The army ends the strike and arrests its leaders.")
                    .only(CLOSED).does(&[Loyal(6), Mood(Of::Labour, -13), Legit(-8), Infamy(3)]).mark("kor_dawn").then("museum", 700, 1200),
            ]),
        step("museum", "The Founder's Return", "scroll",
            "The founder of the broken group has returned to face charges. His first factory stands empty. Former employees want a museum, developers want flats, and his friends ask for a pardon.",
            &[
                choose("Turn it into a museum", "Show both the company's success and its false accounts.")
                    .pay(0, 7).does(&[Legit(7), Mood(Of::Civic, 6), Mood(Of::Business, -4), Now(Prestige, 3)]),
                choose("Pardon the founder", "Business leaders approve, while civic groups see unequal justice.")
                    .does(&[Mood(Of::Business, 8), Mood(Of::Civic, -8), Legit(-6), Now(Approval, -2)]),
                choose("Rent it to new firms", "Offer cheap space to young internet companies.")
                    .pay(10, 9).odds(50, Desk, &[(Did("kor_broken"), 12, "small firms have room to grow"), (Did("kor_loan"), -10, "banks have little left to lend")], &[Plant(Good::Services, 2), Science(90), Mood(Of::Professionals, 7)], &[Now(Cash, -4), Mood(Of::Civic, -4)]),
            ]).echo(&[(Did("kor_soup"), "The union leaders from the car plant have been invited to the site."), (Did("kor_dawn"), "Workers from the cleared plant refuse to take part.")]),
    ]),
    chain("kor_crabs", "The Yellow Sea Boundary", Nation("KOR"), &[Hot(At::Korea, 25)], &[
        step("nets", "Fishing Boats Cross the Line", "boat",
            "In June, fishing boats from both Koreas follow the crabs across the disputed sea boundary, and patrol boats follow them. This morning, two naval vessels collided. Commanders ask for clear instructions.",
            &[
                choose("Force the northern boats back", "Push them across the line without opening fire.")
                    .odds(56, Force, &[(Over(G::Prestige, 45), 8, "the North takes you seriously")], &[Mood(Of::Security, 7), Now(Approval, 4), Heat(At::Korea, 5)], &[Heat(At::Korea, 14), Now(Readiness, -5), Now(Approval, -5)]).mark("kor_pushed").then("wake", 250, 500),
                choose("Propose shared fishing days", "Divide the season between boats from the North and the South.")
                    .pay(25, 4).odds(44, Abroad, &[(Did("kor_flew"), 14, "direct contact with Pyongyang")], &[Heat(At::Korea, -14), With("PRK", 9), Mood(Of::Farmers, 5)], &[Mood(Of::Security, -7), With("PRK", -3)]).mark("kor_calendar").then("wake", 250, 500),
                choose("Keep our boats in port", "Avoid an incident at the expense of the fishermen's income.")
                    .does(&[Heat(At::Korea, -5), Mood(Of::Farmers, -6), Now(Approval, -3)]).then("wake", 250, 500),
            ]),
        step("wake", "A Naval Clash", "medal",
            "A nineteen-minute exchange of fire in the Yellow Sea has killed six sailors. On the same evening, crowds in Seoul were celebrating a football match. The bereaved families ask why the government did not respond sooner.",
            &[
                choose("Attend the funeral privately", "Honour the dead without turning the ceremony into a political event.")
                    .does(&[Legit(5), Mood(Of::Security, 4), Now(Approval, -2)]).mark("kor_cap").then("rule", 500, 900),
                choose("Sink the next intruder", "Order the navy to fire at once, at the risk of a wider war.")
                    .does(&[Heat(At::Korea, 15), With("PRK", -12), Mood(Of::Security, 9), Now(Approval, 5), Infamy(3)]).then("rule", 500, 900),
                choose("Set up a naval hotline", "Let commanders on both sides speak directly before a situation escalates.")
                    .pay(20, 0).odds(50, Abroad, &[(Did("kor_calendar"), 14, "shared fishing days already work"), (Did("kor_pushed"), -8, "the earlier collision is remembered")], &[Heat(At::Korea, -14), With("PRK", 6), Now(Prestige, 4)], &[Mood(Of::Security, -6)]).mark("kor_hotline").then("rule", 500, 900),
            ]),
        step("rule", "Rules of Engagement", "sword",
            "Before firing, patrol boats must follow five steps, from a radio warning to a warning shot. An admiral says that this delay cost his sailors their lives. He asks for three steps, while legal advisers warn of accidental war.",
            &[
                choose("Reduce it to three steps", "The navy can react faster, and mistakes become more likely.")
                    .does(&[Now(Readiness, 6), Mood(Of::Security, 7), Heat(At::Korea, 7), Mood(Of::Civic, -4)]),
                choose("Keep five and buy faster boats", "Give crews better protection without a change to the rules.")
                    .pay(0, 18).does(&[Now(Navy, 5), Heat(At::Korea, -4), Mood(Of::Security, 4)]),
                choose("Put talks first", "Require contact with the northern side before any other step.")
                    .pay(15, 0).odds(48, Abroad, &[(Did("kor_hotline"), 14, "the hotline has worked before")], &[Heat(At::Korea, -14), With("PRK", 8), Now(Prestige, 5)], &[Mood(Of::Security, -9), Now(Approval, -3)]),
                choose("Keep the present rules", "Avoid escalation, although the navy feels let down.")
                    .does(&[Heat(At::Korea, -2), Mood(Of::Security, -5)]),
            ]).echo(&[(Did("kor_cap"), "The families of the fallen sailors have thanked you for attending the funeral.")]),
    ]).again(18),
    chain("kor_evening", "Education and Family Life", Nation("KOR"), &[Over(G::Course, 8)], &[
        step("bus", "Children at Evening Schools", "graduation",
            "Many children attend private cram schools until midnight. Parents spend a large part of their income on them because everyone else does the same. Teachers and doctors warn of exhaustion.",
            &[
                choose("Close cram schools at ten", "Enforce one closing time for the whole country.")
                    .pay(15, 0).odds(50, Home, &[(Over(G::Approval, 50), 10, "parents support the reform")], &[People(Folk::Students, 10), Now(Approval, 5), Mood(Of::Civic, 4)], &[Mood(Of::Business, -6), Now(Approval, -4)]).mark("kor_ten").then("room", 450, 800),
                choose("Offer free evening classes", "State schools provide extra lessons at public expense.")
                    .pay(0, 22).does(&[People(Folk::Students, 5), Science(50), Mood(Of::Professionals, 3), Votes(4)]).then("room", 450, 800),
                choose("Leave the system unchanged", "Results stay high, and so does the pressure on pupils.")
                    .does(&[Science(25), People(Folk::Students, -8), Mood(Of::Business, 3)]).then("room", 450, 800),
            ]),
        step("room", "Young People Without Prospects", "house",
            "Hundreds of thousands of graduates live in tiny rooms in Seoul while they prepare for civil service examinations. Rents are high and secure jobs are few. Many say that they have given up plans for marriage and children.",
            &[
                choose("Build affordable flats", "Fund a hundred thousand homes for young people at cost price.")
                    .pay(5, 34).does(&[People(Folk::Students, 9), Mood(Of::Business, -5), Unrest(-5), Votes(6)]).mark("kor_flats").then("crib", 600, 1000),
                choose("Move ministries out of Seoul", "Create public jobs in the south and ease pressure on rents.")
                    .pay(10, 16).odds(52, Desk, &[(Over(G::Administration, 60), 10, "a well-organised administration")], &[Unrest(-6), Now(Administration, 2), Mood(Of::CivilService, 6), For(Income, 5, 900)], &[Now(Administration, -2), Mood(Of::CivilService, -6)]).then("crib", 600, 1000),
                choose("Tell them to try harder", "Older voters agree, while young people feel insulted.")
                    .does(&[People(Folk::Pensioners, 4), People(Folk::Students, -10), Now(Approval, -4), Unrest(4)]).mark("kor_harder").then("crib", 600, 1000),
            ]),
        step("crib", "A Falling Birth Rate", "bell",
            "Village schools are closing because there are too few children. Statisticians forecast that the population will soon begin to shrink. They ask whether the government will publish the figures and act on them.",
            &[
                choose("Extend leave for fathers", "Publish the forecast and give both parents a year at home.")
                    .pay(15, 24).odds(48, Home, &[(Did("kor_ten"), 8, "families have more time in the evening"), (Did("kor_flats"), 12, "affordable homes are available"), (Did("kor_harder"), -12, "the earlier speech is remembered")], &[People(Folk::Clerks, 9), Now(Approval, 6), For(Production, 2, 2000), Legit(5)], &[Mood(Of::Business, -8), Now(Approval, -3)]),
                choose("Welcome foreign families", "Bring new residents to the southern countryside.")
                    .pay(5, 10).does(&[Region("southeast_asia", 4), People(Folk::Minorities, 7), Mood(Of::Farmers, 3), Mood(Of::Faith, -5)]),
                choose("Rely on robots for care", "Fund machines for the elderly and keep the forecast secret.")
                    .does(&[Plant(Good::Electronics, 1), Legit(-5), Mood(Of::Civic, -5), People(Folk::Pensioners, -4)]),
            ]).echo(&[(Did("kor_flats"), "Many of the new flats are now home to young couples.")]),
    ]).again(20),
];
