//! Canada.
//!
//! Background around 1 January 2000: a referendum in Quebec in 1995 that ended about a
//! point apart, and a bill on the rules of the next one before Parliament; five sixths of
//! the exports sold to one neighbour, and a lumber truce with it that runs out in 2001;
//! cod grounds closed since 1992; treaties with the First Nations still being written;
//! and a northern strait that ice has kept quiet. The rest is fiction.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("can_question", "The Quebec Question", Nation("CAN"), &[], &[
        step("words", "What Counts as a Clear Question?", "scales",
            "The question put to Quebec's voters in 1995 was long and open to interpretation. Government lawyers propose a law that lets Parliament decide in advance whether a referendum question and its majority are clear. Quebec's government rejects the idea.",
            &[
                choose("Pass a law on referendums", "Set clear conditions for any future vote on secession.")
                    .pay(20, 0).odds(56, Home, &[(Over(G::Legitimacy, 55), 10, "voters trust the government as arbiter")], &[Legit(8), Mood(Of::Professionals, 5), Unrest(-4)], &[Unrest(6), Legit(-3)]).mark("can_rules").then("kitchen", 400, 750),
                choose("Offer Quebec a new agreement", "Recognise Quebec as a distinct society, against criticism from the western provinces.")
                    .pay(30, 0).does(&[Unrest(-7), People(Folk::Minorities, 6), Mood(Of::Business, -5), Votes(-6)]).mark("can_deal").then("kitchen", 400, 750),
                choose("Avoid the subject", "Take no action and hope that support for secession declines.")
                    .does(&[Unrest(3), Legit(-3), Now(Administration, 1)]).then("kitchen", 400, 750),
            ]),
        step("kitchen", "A Divided Society", "house",
            "Families, workplaces and towns in Quebec remain divided four years after the last referendum. A television report on one such family has moved viewers across the country. Your advisers suggest a gesture towards the province.",
            &[
                choose("Move federal offices to Quebec", "Bring jobs and museums to the province, although civil servants object.")
                    .pay(5, 14).does(&[People(Folk::Minorities, 7), Unrest(-4), Mood(Of::CivilService, -4), Votes(4)]).then("night", 700, 1200),
                choose("Start a school exchange", "Let pupils from a thousand schools spend a term in the other language region.")
                    .pay(10, 12).odds(60, Desk, &[(Did("can_deal"), 10, "goodwill from the earlier offer")], &[People(Folk::Students, 9), Legit(5), Mood(Of::Civic, 5)], &[Now(Approval, -2), Mood(Of::Farmers, -4)]).mark("can_swap").then("night", 700, 1200),
                choose("Launch a patriotic campaign", "Promote the national flag, which many Quebecers regard as a provocation.")
                    .does(&[Unrest(4), Mood(Of::Security, 4), People(Folk::Minorities, -6)]).mark("can_flag").then("night", 700, 1200),
            ]),
        step("night", "A Third Referendum", "clock",
            "Quebec is voting on independence once again. Late in the evening the two sides are almost level, and the last ballot boxes are still being counted. Large crowds have gathered in Montreal, and the mood is tense but peaceful.",
            &[
                choose("Promise to respect the result", "Accept the decision of the voters, whatever it may be.")
                    .pay(10, 0).odds(60, Home, &[(Did("can_rules"), 10, "the rules are clear to everyone"), (Did("can_swap"), 10, "the school exchange built goodwill"), (Did("can_flag"), -12, "the flag campaign is remembered")], &[Legit(12), Unrest(-12), Now(Prestige, 6)], &[Unrest(9), Legit(-7), For(Income, -10, 700)]),
                choose("Offer reform before the result", "Promise Quebec more autonomy in a last appeal to undecided voters.")
                    .pay(20, 10).does(&[Unrest(-8), Votes(-8), Mood(Of::Business, -6), People(Folk::Minorities, 8)]),
                choose("Stop the count", "Halt the counting of votes for alleged security reasons.")
                    .only(CLOSED).does(&[Loyal(5), Legit(-12), Unrest(12), With("FRA", -6)]),
                choose("Make no statement", "Wait for the result without addressing the public.")
                    .does(&[Legit(-3), Now(Approval, -3)]),
            ]).echo(&[(Did("can_deal"), "Supporters of unity recall the agreement that you offered Quebec.")]),
    ]),
    chain("can_plank", "The Lumber Dispute", Nation("CAN"), &[Over(G::Course, 1)], &[
        step("duty", "American Duties on Timber", "tractor",
            "The trade agreement on timber has expired, and Washington has imposed a duty of twenty-seven per cent on Canadian lumber. Sawmills in British Columbia are closing. Thousands of workers wait for the government's answer.",
            &[
                choose("Take the case to court", "Challenge the duty before trade panels, which may take years.")
                    .pay(20, 5).odds(52, Abroad, &[(Likes("USA", 55), 8, "good relations with Washington")], &[For(Income, 10, 1200), Now(Prestige, 4), Mood(Of::Labour, 6)], &[With("USA", -5), Mood(Of::Labour, -6)]).mark("can_court").then("deal", 500, 900),
                choose("Tax electricity exports", "Raise the price of power for northern American states in return.")
                    .pay(15, 0).does(&[With("USA", -10), Now(Approval, 5), For(Income, 5, 700), Mood(Of::Business, -5)]).mark("can_meter").then("deal", 500, 900),
                choose("Subsidise the sawmills", "Protect jobs with public money while the dispute continues.")
                    .pay(0, 22).does(&[Mood(Of::Labour, 7), Unrest(-3), With("USA", -2)]).then("deal", 500, 900),
                choose("Accept an export quota", "End the dispute quickly by limiting sales to the United States.")
                    .does(&[With("USA", 6), Mood(Of::Labour, -7), Now(Approval, -3)]).then("deal", 500, 900),
            ]),
        step("deal", "An American Offer", "envelope",
            "Washington offers to return four of the five billion dollars that it has collected in duties. In exchange, Canada must drop its legal claims. The mills need the money now, while the lawyers expect to win the full amount.",
            &[
                choose("Accept four billion", "The mills reopen, although critics call it a surrender.")
                    .does(&[Now(Cash, 14), With("USA", 7), Mood(Of::Labour, 4), Legit(-3), Now(Approval, -3)]).then("beetle", 500, 900),
                choose("Insist on the full amount", "Continue the case and risk a longer dispute.")
                    .odds(44, Abroad, &[(Did("can_court"), 14, "a strong legal position"), (Did("can_meter"), -8, "resentment over the electricity tax")], &[Now(Cash, 20), Now(Prestige, 6), Now(Approval, 4)], &[With("USA", -9), Mood(Of::Labour, -7)]).then("beetle", 500, 900),
                choose("Find new buyers in Japan", "Adapt production to Japanese building standards.")
                    .pay(15, 10).odds(52, Desk, &[], &[With("JPN", 8), For(Income, 9, 1600), Region("east_asia", 2)], &[Now(Cash, -4), Mood(Of::Business, -4)]).mark("can_osaka").then("beetle", 500, 900),
            ]),
        step("beetle", "Beetles in the Forest", "warning",
            "Mild winters have allowed a bark beetle to spread through the forests of British Columbia. An area the size of a small European country is dying. Foresters want rapid felling, while indigenous leaders propose controlled burning.",
            &[
                choose("Fell the damaged forest quickly", "The timber earns money now, but little will be left for later years.")
                    .does(&[For(Income, 9, 700), Mood(Of::Labour, 6), Mood(Of::Civic, -8), Now(FoodCapacity, -2)]),
                choose("Use controlled burning", "Combine traditional knowledge with modern forestry to renew the forest in stages.")
                    .pay(10, 12).odds(56, Desk, &[(Did("can_osaka"), 8, "new markets give the mills time")], &[People(Folk::Minorities, 9), Mood(Of::Civic, 7), Legit(5), Science(40)], &[Unrest(4), Now(Cash, -6)]),
                choose("Only monitor the damage", "Record the losses without taking further action.")
                    .does(&[Mood(Of::Civic, -5), Now(Approval, -3), Now(Administration, 1)]),
            ]).echo(&[(Did("can_osaka"), "Buyers in Japan have accepted timber from the damaged forests.")]),
    ]),
    chain("can_net", "The Fishing Communities", Nation("CAN"), &[], &[
        step("harbour", "A Coast Without Cod", "boat",
            "The cod fishery has been closed for eight years because stocks collapsed. Support payments to fishing families end in May. Coastal towns ask whether the government will extend them or reopen the fishing grounds.",
            &[
                choose("Extend payments for five years", "Families remain on the coast and wait for the stocks to recover.")
                    .pay(0, 14).does(&[Mood(Of::Labour, 5), Unrest(-4), Mood(Of::Business, -3), Votes(3)]).mark("can_painted").then("road", 450, 800),
                choose("Permit a small catch", "Allow limited fishing, at the risk of another collapse.")
                    .odds(40, Luck, &[], &[Now(FoodCapacity, 3), Mood(Of::Farmers, 6), Now(Approval, 3)], &[Mood(Of::Civic, -7), Now(FoodCapacity, -2), Legit(-3)]).then("road", 450, 800),
                choose("Train workers for offshore oil", "Offer secure jobs on platforms in place of fishing.")
                    .pay(5, 16).does(&[Plant(Good::Oil, 1), People(Folk::Workers, 6), Mood(Of::Farmers, -4)]).mark("can_weld").then("road", 450, 800),
                choose("Let the payments end", "Save money, while many families leave for Alberta.")
                    .does(&[Now(Cash, 5), Unrest(6), Mood(Of::Labour, -8), People(Folk::Workers, -5)]).then("road", 450, 800),
            ]),
        step("road", "A Remote Village Votes to Move", "map",
            "Almost all residents of a remote coastal village want to be resettled at public expense. The rules require nine in ten to agree, and a few elderly residents refuse. The ferry service costs a million dollars a year.",
            &[
                choose("Keep the ferry running", "Respect those who wish to stay, despite the cost.")
                    .pay(0, 6).does(&[Legit(5), Now(Approval, 3), Mood(Of::Business, -3)]).mark("can_ferry").then("table", 600, 1000),
                choose("Move the village with its church", "Preserve the community in a new place with road access.")
                    .pay(5, 10).odds(58, Desk, &[], &[Legit(6), People(Folk::Pensioners, 7), Mood(Of::Faith, 5)], &[Now(Cash, -4), Mood(Of::Faith, -6)]).then("table", 600, 1000),
                choose("Enforce the majority decision", "End public services once the vote has passed.")
                    .does(&[Now(Cash, 3), Legit(-5), Mood(Of::Civic, -5), Now(Administration, 1)]).then("table", 600, 1000),
            ]),
        step("table", "Indigenous Fishing Rights", "handshake",
            "A court has confirmed that a treaty of 1760 gives the Mi'kmaq the right to fish and trade. Other fishermen fear for their income, and traps have been destroyed. Mi'kmaq leaders ask for talks between equals.",
            &[
                choose("Negotiate a shared season", "Divide the catch by agreement between both communities.")
                    .pay(20, 8).odds(54, Home, &[(Did("can_ferry"), 10, "earlier support for the coast"), (Did("can_weld"), 6, "other jobs reduce the pressure")], &[People(Folk::Minorities, 13), Legit(9), Unrest(-7)], &[Mood(Of::Farmers, -7), Unrest(5)]),
                choose("Buy licences for the Mi'kmaq", "Pay existing owners to give up some of their fishing rights.")
                    .pay(0, 18).does(&[People(Folk::Minorities, 7), Mood(Of::Farmers, 2), Unrest(-3)]),
                choose("Send the coastguard", "Remove the traps by force, which will be condemned across the country.")
                    .does(&[Unrest(8), People(Folk::Minorities, -12), Mood(Of::Farmers, 5), Now(Prestige, -4)]),
            ]).echo(&[(Did("can_painted"), "Fishing families on support payments have returned to sea for lobster.")]),
    ]),
    chain("can_ice", "The Melting Arctic", Nation("CAN"), &[Over(G::Course, 9)], &[
        step("ship", "An Unannounced Ship", "compass",
            "A foreign freighter has entered the Northwest Passage without notice and stopped near a small Arctic settlement. Its captain regards the route as open to all. Canada has no harbour or coastguard station in the area.",
            &[
                choose("Build an Arctic harbour", "Station a tug and customs officers to support Canada's claim.")
                    .pay(5, 28).does(&[Now(Navy, 5), Now(Prestige, 5), People(Folk::Minorities, 6), With("USA", -4)]).mark("can_harbour").then("seed", 500, 900),
                choose("Reach an accord with Washington", "Agree that American ships ask for passage without settling the legal question.")
                    .pay(20, 0).odds(58, Abroad, &[(Likes("USA", 50), 10, "good contacts in Washington")], &[With("USA", 9), For(Income, 6, 1500)], &[Now(Prestige, -4), Votes(-6)]).then("seed", 500, 900),
                choose("Rely on the ice as a barrier", "Avoid the expense and accept the risk of accidents.")
                    .does(&[Now(Prestige, -4), Mood(Of::Security, -5), Now(Cash, 2)]).then("seed", 500, 900),
            ]),
        step("seed", "Thawing Ground", "warning",
            "The frozen ground beneath Arctic settlements is thawing, and houses, tanks and roads are sinking. Residents ask for help to rebuild. A mining company offers to pay for a new village in return for access to diamonds.",
            &[
                choose("Stabilise the houses", "Raise buildings on adjustable supports at public expense.")
                    .pay(5, 20).does(&[People(Folk::Minorities, 9), Legit(5), Mood(Of::Civic, 4)]).mark("can_jacks").then("light", 600, 1000),
                choose("Accept the mining offer", "The village gets modern services, and the caribou herds lose their land.")
                    .odds(52, Desk, &[(Did("can_harbour"), 12, "the harbour can handle the ore")], &[Plant(Good::Metals, 2), For(Income, 9, 1500), Unrest(-3)], &[Mood(Of::Civic, -8), People(Folk::Minorities, -7)]).then("light", 600, 1000),
                choose("Commission a study", "Gather scientific data while the damage continues.")
                    .does(&[Science(30), People(Folk::Minorities, -5), Now(Approval, -2)]).then("light", 600, 1000),
            ]),
        step("light", "Claims to the Polar Seabed", "star",
            "Several countries claim the seabed around the North Pole and its resources. An international conference will discuss the matter. A young representative of the Arctic communities has asked to speak for Canada.",
            &[
                choose("Let her speak freely", "Give the people of the north a voice, whatever they say about mining.")
                    .does(&[Now(Prestige, 5), People(Folk::Minorities, 6), Mood(Of::Business, -5), Votes(-2)]),
                choose("Present a formal claim", "Submit scientific maps to the United Nations commission.")
                    .pay(20, 8).odds(50, Abroad, &[(Did("can_harbour"), 14, "the new harbour shows presence"), (Did("can_jacks"), 8, "well-kept Arctic communities")], &[Now(Prestige, 9), For(Income, 8, 1800), Legit(4)], &[With("RUS", -8), With("USA", -4)]),
                choose("Give her a prepared speech", "Control the message and lose the trust of the communities.")
                    .does(&[Legit(-4), Mood(Of::Civic, -5), Mood(Of::Business, 4)]),
            ]).echo(&[(Did("can_harbour"), "Several ships now call at the Arctic harbour each summer.")]),
    ]).again(20),
];
