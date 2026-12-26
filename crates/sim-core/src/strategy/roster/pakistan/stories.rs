//! Pakistan.
//!
//! Background around 1 January 2000: a general had taken power in October 1999, courts
//! and assemblies waited to hear what they were now for; about half of the revenue went
//! to creditors; four in ten adults could read; canals from the nineteenth century
//! watered most of the harvest; dozens of army firms made cement and cereals; and at the
//! line of control in Kashmir soldiers faced each other on glaciers. The rest is fiction.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("pak_oath", "Army, Courts and Elections", Nation("PAK"), &[], &[
        step("judges", "A New Oath for the Judges", "scales",
            "The military government has asked the judges of the Supreme Court to swear a new oath that no longer mentions the constitution. Six of the thirteen judges are expected to refuse. The court asks how the government will treat them.",
            &[
                choose("Keep the old oath", "The court stays independent, and loyal officers are displeased.")
                    .pay(10, 0).does(&[Legit(8), Mood(Of::Professionals, 7), With("GBR", 4), Loyal(-6)]).mark("pak_old_oath").then("three", 400, 700),
                choose("Demand the new oath", "Judges who refuse lose their posts, and lawyers protest.")
                    .does(&[Loyal(5), Legit(-6), Mood(Of::Professionals, -8), Now(EliteSupport, 3)]).mark("pak_new_oath").then("three", 400, 700),
                choose("Postpone the oath", "The question remains open, and the court's work slows.")
                    .does(&[Legit(-2), Now(Administration, -1), Mood(Of::Civic, 2)]).then("three", 400, 700),
            ]),
        step("three", "The Three-Year Limit", "calendar",
            "The Supreme Court has accepted the military takeover as necessary but set a limit of three years. After that, elections must be held. Advisers have prepared one plan with a fixed date and another that leaves the date open.",
            &[
                choose("Announce an election date", "Name a day in October and begin preparations.")
                    .pay(15, 0).does(&[Legit(9), With("USA", 6), With("GBR", 6), Mood(Of::Civic, 7), Loyal(-7)]).mark("pak_day").then("uniform", 600, 1000),
                choose("Hold a referendum on your rule", "Ask voters to confirm your presidency without an opponent.")
                    .only(CLOSED).pay(0, 8).odds(46, Home, &[(Over(G::Approval, 55), 14, "you are popular with traders"), (Did("pak_new_oath"), -8, "lawyers are watching the count")], &[Loyal(7), Now(Approval, 4)], &[Legit(-9), With("USA", -4)]).then("uniform", 600, 1000),
                choose("Leave the date open", "Keep control of the timetable at the expense of credibility.")
                    .does(&[Legit(-5), Loyal(4), Mood(Of::Professionals, -5)]).then("uniform", 600, 1000),
            ]),
        step("uniform", "President or Army Chief", "medal",
            "The head of state still commands the army. Judges and opposition parties say that one person may not hold both offices. The generals warn that a civilian president would lose their loyalty.",
            &[
                choose("Give up the army command", "Govern as a civilian president and accept less control over the military.")
                    .pay(10, 0).odds(54, Home, &[(Did("pak_day"), 12, "you named the election date yourself")], &[Legit(10), Now(Prestige, 6), With("all", 2)], &[Loyal(-12), Legit(4)]),
                choose("Keep the army command", "Military support is secure, but legitimacy suffers.")
                    .does(&[Loyal(8), Legit(-6), Mood(Of::Civic, -6), With("GBR", -4)]),
                choose("Delay the decision", "Hold both posts for now and leave officials unsure of who is in charge.")
                    .does(&[Now(Administration, -2), Now(EliteSupport, 3), Legit(-1)]),
            ]).echo(&[(Did("pak_old_oath"), "The judges who kept the old oath are respected throughout the legal profession.")]),
    ]),
    chain("pak_glacier", "The Kashmir Dispute", Nation("PAK"), &[], &[
        step("glacier", "The Siachen Glacier", "flag",
            "Indian and Pakistani troops have faced each other on a glacier in the high mountains since 1984. More soldiers die from cold and avalanches than from fighting. Officers on the spot ask whether their presence there is still worth the cost.",
            &[
                choose("Propose a joint withdrawal", "Offer India a simultaneous retreat from the glacier.")
                    .pay(20, 0).odds(42, Abroad, &[(Cool(At::Kashmir, 50), 12, "recent calm on the line")], &[Heat(At::Kashmir, -14), With("IND", 10), Now(Prestige, 6)], &[Loyal(-5), Mood(Of::Security, -7)]).mark("pak_kettle").then("letterbox", 500, 900),
                choose("Improve equipment for the troops", "Better tents and clothing reduce losses, but the deployment continues.")
                    .pay(0, 10).does(&[Mood(Of::Security, 6), Now(Readiness, 3)]).then("letterbox", 500, 900),
                choose("Occupy the next ridge", "Gain a stronger position at the risk of renewed fighting.")
                    .does(&[Heat(At::Kashmir, 12), With("IND", -9), Loyal(5), Now(Tension, 3)]).mark("pak_ridge").then("letterbox", 500, 900),
            ]),
        step("letterbox", "Divided Families in Kashmir", "envelope",
            "Families on both sides of the line of control live within sight of each other but can hardly keep in touch. A letter takes eleven weeks to arrive. Village elders ask both governments to open a crossing.",
            &[
                choose("Open a crossing once a week", "Let families meet under the supervision of both armies.")
                    .pay(15, 5).odds(50, Abroad, &[(Did("pak_kettle"), 14, "regular contact between the two staffs"), (Did("pak_ridge"), -14, "the fighting for the ridge is remembered")], &[Heat(At::Kashmir, -16), With("IND", 12), People(Folk::Minorities, 8), Legit(4)], &[With("IND", -4), Mood(Of::Security, -6)]).mark("pak_bridge").then("cricket", 600, 1000),
                choose("Tolerate local contacts", "Allow shepherds to carry letters across the line without a formal agreement.")
                    .does(&[Heat(At::Kashmir, -5), With("IND", 3), Mood(Of::Security, -5)]).then("cricket", 600, 1000),
                choose("Tighten controls", "Security comes first, and the families remain separated.")
                    .does(&[Loyal(3), Mood(Of::Civic, -4), Heat(At::Kashmir, 4)]).then("cricket", 600, 1000),
            ]),
        step("cricket", "Cricket Diplomacy", "star",
            "The Indian cricket team is playing in Lahore for the first time in years. Tens of thousands of visitors have come, and the mood is friendly. Your advisers suggest using the match for an informal meeting with India's prime minister.",
            &[
                choose("Invite the Indian leader", "Watch the match together and speak in private.")
                    .pay(15, 0).odds(58, Abroad, &[(Did("pak_bridge"), 12, "the crossing has built trust")], &[With("IND", 14), Heat(At::Kashmir, -14), Now(Approval, 6), Now(Prestige, 5)], &[Now(Approval, -3), Mood(Of::Security, -5)]),
                choose("Attend alone", "Support the home team and avoid a political gesture.")
                    .does(&[Now(Approval, 5), With("IND", -3), For(Income, -3, 200)]),
                choose("Exclude spectators", "The match is safe, but the opportunity is lost.")
                    .does(&[Mood(Of::Security, 4), Now(Approval, -5), With("IND", -5)]),
            ]),
    ]),
    chain("pak_bakery", "Army Business and Land", Nation("PAK"), &[Over(G::Course, 1)], &[
        step("cornflakes", "Companies Run by the Army", "package",
            "Foundations linked to the army own cement works, banks, farms and food factories. An audit shows that they pay little tax and win most public contracts. Private firms demand equal treatment.",
            &[
                choose("Tax them like other firms", "Raise revenue and gain credibility, at the cost of the officers' support.")
                    .pay(20, 0).odds(48, Desk, &[(Over(G::Administration, 60), 10, "a capable tax administration")], &[For(Income, 14, 1600), Legit(7), Mood(Of::Business, 6)], &[Loyal(-9), Now(EliteSupport, -4)]).mark("pak_tax").then("plot", 500, 900),
                choose("Publish the audit", "The public learns the facts, but no rules are changed.")
                    .does(&[Legit(4), Mood(Of::Civic, 5), Loyal(-5)]).then("plot", 500, 900),
                choose("Grant them more contracts", "Officers gain new income from fuel and housing projects.")
                    .does(&[Loyal(7), Mood(Of::Business, -6), Legit(-4), Now(Cash, 8)]).mark("pak_lawns").then("plot", 500, 900),
            ]),
        step("plot", "Tenant Farmers' Protest", "grains",
            "Farmland that tenant families have worked for a century is to be given to a retired officer. The tenants refuse to leave and demand ownership. Protests are spreading to other estates run by the army.",
            &[
                choose("Give the land to the tenants", "Compensate the officer and transfer ownership to the families.")
                    .pay(15, 10).does(&[Unrest(-8), Mood(Of::Farmers, -5), People(Folk::Farmers, 10), Legit(6), Loyal(-6)]).mark("pak_fields").then("river", 600, 1000),
                choose("Offer written contracts", "Tenants receive legal papers but must still give up half of the harvest.")
                    .does(&[Unrest(-2), People(Folk::Farmers, 2), Loyal(1), Legit(-1)]).then("river", 600, 1000),
                choose("Surround the villages", "Troops cut off supplies to break the protest.")
                    .does(&[Unrest(9), Legit(-7), Infamy(4), Loyal(5), People(Folk::Farmers, -11)]).then("river", 600, 1000),
            ]),
        step("river", "Salt Water in the Delta", "waves",
            "So much water is taken from the Indus upstream that the sea is moving inland. Wells in the last villages of the delta have turned salty. Fishermen from Sindh ask the government to guarantee a minimum flow.",
            &[
                choose("Guarantee water for the delta", "Sindh gains, and farmers in Punjab must accept less.")
                    .pay(25, 5).odds(47, Desk, &[(Did("pak_fields"), 10, "earlier land reform built trust")], &[Unrest(-9), Legit(8), Now(FoodCapacity, 3)], &[Mood(Of::Farmers, -8), Now(FoodCapacity, -3)]),
                choose("Line the canals", "Spend heavily to stop leaks and share the water that is saved.")
                    .pay(5, 24).does(&[Now(FoodCapacity, 7), Mood(Of::Farmers, 5), Plant(Good::Machinery, 1)]),
                choose("Resettle the villages", "Move families inland and leave the water shares unchanged.")
                    .does(&[Now(Cash, -5), Unrest(4), People(Folk::Minorities, -5), Legit(-2)]),
            ]).echo(&[(Did("pak_lawns"), "The new army housing estates use a large share of the local water."), (Did("pak_tax"), "The army's companies have begun to publish their tax payments.")]),
    ]),
    chain("pak_channels", "Media, Power and Schools", Nation("PAK"), &[Over(G::Course, 8)], &[
        step("anchor", "Private Television Channels", "megaphone",
            "About sixty private television channels now compete for viewers. During a live programme, a presenter asked a general how he had paid for his house. Officers demand action against the channel, while the public wants an answer.",
            &[
                choose("Answer the question openly", "Publish the figures and accept criticism of the officers' wealth.")
                    .pay(10, 0).does(&[Legit(7), Mood(Of::Civic, 7), Loyal(-6), Now(Approval, 2), Mood(Of::Security, -5)]).mark("pak_house").then("load", 500, 900),
                choose("Put pressure on the owners", "The channel loses state advertising until it becomes more careful.")
                    .does(&[Loyal(4), Mood(Of::Civic, -6), Legit(-3)]).then("load", 500, 900),
                choose("Ban the channel", "The presenter continues in public meetings, and protests grow.")
                    .does(&[Loyal(6), Legit(-7), Unrest(6), With("USA", -4), Mood(Of::Professionals, -6)]).mark("pak_dark").then("load", 500, 900),
            ]),
        step("load", "Power Cuts in Faisalabad", "lightning",
            "Electricity in Faisalabad fails for up to sixteen hours a day, and textile mills are standing still. Power stations cannot buy fuel because mills, ministries and the state itself do not pay their bills. Workers are blocking the railway.",
            &[
                choose("Pay off all the debts at once", "Supply returns immediately, but the causes of the debt remain.")
                    .pay(0, 34).does(&[Unrest(-9), For(Income, 6, 600), Mood(Of::Labour, 7)]).then("girl", 600, 1000),
                choose("Cut off those who do not pay", "Begin with government ministries to show that the rule applies to all.")
                    .pay(15, 0).odds(47, Desk, &[(Did("pak_house"), 10, "you have been open about your own finances")], &[Now(EnergyCapacity, 9), Legit(6), Now(Administration, 2)], &[Now(EliteSupport, -5), Unrest(5)]).mark("pak_candles").then("girl", 600, 1000),
                choose("Subsidise solar panels", "Homes and shops become less dependent on the public grid.")
                    .pay(5, 16).does(&[Now(EnergyCapacity, 5), Mood(Of::Business, 4), Now(Administration, -1)]).then("girl", 600, 1000),
                choose("Appoint a commission", "A report is promised, while the power cuts continue.")
                    .does(&[Unrest(7), Mood(Of::Labour, -7), Now(Approval, -4)]).then("girl", 600, 1000),
            ]),
        step("girl", "Reopening Girls' Schools", "book",
            "The army has driven militants out of a northern valley, and the girls' school has reopened. Many parents are still afraid to send their daughters. Teachers ask for lasting protection and safer transport.",
            &[
                choose("Post a guard at every school", "Pay local men to protect the schools and reassure families.")
                    .pay(5, 14).does(&[Legit(5), People(Folk::Students, 8), Mood(Of::Security, 3), Science(30), With("GBR", 4)]),
                choose("Build a thousand schools", "Expand girls' education across the north, against conservative opposition.")
                    .pay(20, 26).odds(54, Desk, &[(Did("pak_candles"), 10, "public bills are being paid")], &[Science(90), People(Folk::Farmers, 9), Now(Prestige, 6), Legit(6)], &[Now(Approval, -3), Mood(Of::Faith, -7)]),
                choose("Offer lessons at home", "Avoid conflict with conservatives, while the schools empty.")
                    .does(&[Mood(Of::Faith, 5), Legit(-6), People(Folk::Students, -8), Mood(Of::Civic, -7)]),
            ]).echo(&[(Did("pak_dark"), "The banned presenter has reported on the reopened schools.")]),
    ]).again(20),
];
