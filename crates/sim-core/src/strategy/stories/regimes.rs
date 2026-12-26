//! Stories that belong to a system of rule rather than to a country.
//!
//! Every system is told from the inside, with its own logic, its own strengths and the
//! questions it finds hardest. All of it is authored fiction.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    // ---- Elected governments -----------------------------------------------------
    chain("vote_coalition", "A Leadership Challenge", System(VOTE), &[], &[
        step("leak", "A Leaked Conversation", "newspaper",
            "A newspaper has published remarks that you made at a private dinner with nine colleagues. All of them deny being the source. The party is waiting to see how you respond.",
            &[
                choose("Admit it with good humour", "Quote the worst remark yourself and hope that the public forgives it.")
                    .odds(56, Circle, &[(Over(G::Approval, 55), 8, "high approval among voters")], &[Now(Approval, 3), Votes(4)], &[Now(Approval, -2), Now(LegislativeSupport, -2)]).then("rival", 300, 600),
                choose("Find the source", "Give each colleague different information and see what is published.")
                    .pay(15, 0).odds(60, Desk, &[], &[Now(LegislativeSupport, 4), Now(Administration, 1)], &[Now(LegislativeSupport, -5)]).mark("vote_hunt").then("rival", 300, 600),
                choose("Decline to comment", "Wait for interest to fade and accept some lost approval.")
                    .does(&[Now(Approval, -2)]).then("rival", 300, 600),
            ]),
        step("rival", "A Rival in the Cabinet", "user",
            "Your most popular minister has denied for the third time this month any wish to replace you. Journalists and party members take this as a sign of ambition. Your advisers want the matter settled.",
            &[
                choose("Give them a difficult ministry", "Move the rival to the health department, where popularity is hard to keep.")
                    .does(&[Now(LegislativeSupport, 2), Votes(-3), Now(Administration, 1)]).mark("vote_promoted").then("vote", 300, 600),
                choose("Dismiss them", "Remove the rival and risk a revolt among their supporters.")
                    .odds(52, Circle, &[(Did("vote_hunt"), 6, "the party respects your firmness")], &[Now(LegislativeSupport, 5), Legit(2)], &[Now(LegislativeSupport, -7), Votes(-8)]).lost("vote", 120, 300),
                choose("Agree on a later handover", "Promise in private to step down in the rival's favour one day.")
                    .pay(10, 0).does(&[Now(LegislativeSupport, 4), Legit(-1)]).then("vote", 400, 700),
                choose("Express full confidence", "Keep the rival in office and accept lasting doubts about your position.")
                    .does(&[Now(LegislativeSupport, -2)]).then("vote", 300, 600),
            ]),
        step("vote", "A Vote of Confidence", "gavel",
            "Enough members of your own party have signed a demand for a vote on your leadership. It will be held this evening. Many who owe their careers to you will not say how they intend to vote.",
            &[
                choose("Speak to the members", "Explain your record and what you still want to achieve.")
                    .odds(58, Circle, &[(Did("vote_promoted"), 5, "your main rival is occupied with health")], &[Now(LegislativeSupport, 9), Legit(4), Now(Approval, 2)], &[Now(LegislativeSupport, -9), Legit(-4), Now(Approval, -3)]),
                choose("Offer favours for votes", "Promise local projects and posts, at the expense of your legitimacy.")
                    .pay(25, 6).does(&[Now(LegislativeSupport, 5), Legit(-4)]),
                choose("Continue with your work", "Show calm and let the members decide without a campaign.")
                    .odds(50, Home, &[], &[Now(LegislativeSupport, 5), Legit(3)], &[Now(LegislativeSupport, -7), Now(Approval, -2)]),
            ]),
    ]).again(12).driven(&[(Under(G::Approval, 48), 12), (Over(G::Office, 3), 5)]),
    chain("vote_press", "The Press and the Government", System(VOTE), &[Over(G::Course, 1)], &[
        step("folder", "The Helicopter Contracts", "envelope",
            "A reporter has obtained forty pages on irregular helicopter purchases by the defence ministry. She will publish on Sunday and asks for a comment. The defence minister wants to avoid the subject.",
            &[
                choose("Publish all the files", "Accept short-term damage in return for public trust.")
                    .does(&[Legit(8), Now(Approval, -3), Now(LegislativeSupport, -3), Mood(Of::Civic, 6)]).mark("vote_open").then("trial", 400, 700),
                choose("Ban the publication", "Cite national security and risk defeat in court.")
                    .odds(38, Desk, &[(Lives(Statute::FreePress), -12, "the courts protect a free press")], &[Now(Influence, 10)], &[Legit(-9), Mood(Of::Civic, -9), Now(Approval, -4)]).lost("trial", 200, 400),
                choose("Brief a friendlier newspaper", "Offer a rival journalist the government's version first.")
                    .pay(15, 0).odds(54, Luck, &[], &[Now(Approval, 1)], &[Legit(-6), Now(Approval, -3)]).then("trial", 400, 700),
                choose("Refuse to comment", "Avoid a statement and accept suspicion.")
                    .does(&[Legit(-3), Now(Approval, -1)]).then("trial", 400, 700),
            ]),
        step("trial", "The Parliamentary Inquiry", "gavel",
            "A parliamentary inquiry has called you as a witness. The hearing is broadcast live. The first question concerns a telephone call about the helicopter contracts.",
            &[
                choose("Tell the truth", "Answer every question in full, whatever the political cost.")
                    .odds(70, Home, &[(Did("vote_open"), 15, "you published the files yourself")], &[Legit(9), Now(Approval, 3)], &[Now(Approval, -4), Now(LegislativeSupport, -4), Legit(3)]),
                choose("Claim not to remember", "Avoid a direct answer, which damages your credibility.")
                    .does(&[Legit(-6), Now(LegislativeSupport, 1)]),
                choose("Dismiss the defence minister", "Let the minister take responsibility for the contracts.")
                    .does(&[Now(LegislativeSupport, -4), Now(Approval, 1), Mood(Of::Security, -4)]),
            ]),
    ]).again(13),
    chain("vote_outsider", "A New Party", System(VOTE), &[Over(G::Course, 3)], &[
        step("comic", "A Television Star in Politics", "megaphone",
            "A television cook has founded a party that attacks all established politicians. Polls give her eleven per cent. Your adviser considers her programme too thin to govern with, but voters are listening.",
            &[
                choose("Adopt her best proposals", "Take up shorter waiting times and other popular ideas.")
                    .pay(5, 10).does(&[Votes(8), For(PublicMood, 2, 720)]).mark("vote_borrowed").then("debate", 300, 600),
                choose("Debate with her", "Challenge her programme in public, which may help either side.")
                    .odds(47, Circle, &[(Over(G::Approval, 55), 8, "high approval among voters")], &[Votes(12), Legit(4)], &[Votes(-12)]).then("debate", 300, 600),
                choose("Ignore her", "Give her no attention while her support continues to grow.")
                    .does(&[Votes(-7)]).then("debate", 300, 600),
            ]),
        step("debate", "No Majority without Her", "scales",
            "After regional elections, no majority is possible without the new party. Your own party has promised never to work with it. A decision is needed before the legislature meets.",
            &[
                choose("Form a minority government", "Seek a new majority for every law, which slows decisions.")
                    .does(&[Now(LegislativeSupport, -5), Legit(4), Now(Influence, -5)]),
                choose("Offer her the farm ministry", "Share power with the new party and break an earlier promise.")
                    .pay(15, 0).odds(56, Home, &[(Did("vote_borrowed"), 10, "your programmes already overlap")], &[Now(LegislativeSupport, 7), Mood(Of::Farmers, 7)], &[Now(LegislativeSupport, -4), Votes(-8)]),
                choose("Change the voting rules", "Propose a twelve per cent threshold that keeps small parties out.")
                    .pay(20, 0).does(&[Now(LegislativeSupport, 5), Legit(-9), Mood(Of::Civic, -8)]),
            ]),
    ]).again(14).driven(&[(Under(G::Legitimacy, 50), 10), (Over(G::Unrest, 25), 6)]),
    // ---- Single-party states -----------------------------------------------------
    chain("party_congress", "The Party Congress", System(PARTY), &[], &[
        step("list", "The List of Delegates", "users",
            "The party congress meets in the autumn. Officially it will discuss the future of the country, but the main dispute concerns senior posts. Every faction wants its members in leading positions.",
            &[
                choose("Promote by results", "Reward officials whose provinces and factories perform well.")
                    .pay(20, 0).does(&[Now(Administration, 3), Loyal(-6), Legit(4)]).mark("party_merit").then("theses", 200, 400),
                choose("Balance the factions", "Give each group a share of the posts.")
                    .pay(10, 0).does(&[Loyal(6), Now(EliteSupport, 3)]).then("theses", 200, 400),
                choose("Appoint only loyal supporters", "Strengthen personal control and risk opposition from the excluded.")
                    .odds(56, Circle, &[], &[Loyal(9), Now(Influence, 15)], &[Loyal(-9), Now(EliteSupport, -5)]).then("theses", 200, 400),
                choose("Keep the previous list", "Avoid conflict and delay the renewal of the leadership.")
                    .does(&[Heir(-4)]).then("theses", 200, 400),
            ]),
        step("theses", "The Resolution on Business", "scroll",
            "The drafting committee has argued for eleven weeks over the status of private business. It may be tolerated, permitted or encouraged. The finance ministry estimates that nine million jobs depend on the choice.",
            &[
                choose("Encourage private business", "Promote growth against the wishes of traditional party members.")
                    .pay(15, 0).does(&[For(Income, 14, 2000), Mood(Of::Business, 9), Loyal(-5), Mood(Of::Labour, -3)]).mark("party_market").then("hall", 60, 120),
                choose("Permit private business", "Choose a compromise that all factions can accept.")
                    .does(&[For(Income, 6, 1600), Loyal(1)]).then("hall", 60, 120),
                choose("Tolerate it under party control", "Satisfy the veterans at the expense of new firms.")
                    .does(&[Loyal(6), Mood(Of::Labour, 4), Mood(Of::Business, -7)]).then("hall", 60, 120),
            ]),
        step("hall", "A Delegate Abstains", "gavel",
            "Two thousand three hundred delegates vote for the resolution, and one abstains. She represents a mining district and says that she does not understand the text. She asks the leadership to explain it.",
            &[
                choose("Explain the resolution", "Answer her openly in front of the congress.")
                    .odds(66, Home, &[(Did("party_merit"), 8, "newly promoted delegates support you")], &[Legit(9), Now(Approval, 3), Loyal(2)], &[Loyal(-5)]),
                choose("Record a unanimous vote", "Leave the abstention out of the minutes.")
                    .does(&[Loyal(3), Legit(-3)]),
                choose("Invite her into the leadership", "Give her a seat on the Central Committee as a critical voice.")
                    .pay(10, 0).does(&[Legit(5), Heir(5), Now(Administration, 1), Loyal(-3)]),
            ]),
    ]).again(12),
    chain("party_numbers", "False Statistics", System(PARTY), &[Over(G::Course, 1)], &[
        step("harvest", "The Harvest Figures", "chart",
            "Every province reports that it has exceeded the harvest plan by the same amount. A statistician has compared the reports with freight records. They suggest that a third of the harvest does not exist.",
            &[
                choose("Send inspectors", "Check the grain stores without warning, against local resistance.")
                    .pay(15, 4).odds(60, Desk, &[], &[Now(Administration, 4), Legit(5), Now(FoodCapacity, 3)], &[Loyal(-6), Now(Administration, 1)]).mark("party_scales").then("flood", 500, 900),
                choose("Offer an amnesty", "Spare officials who correct their figures before the end of the month.")
                    .does(&[Now(Administration, 2), Loyal(2), Legit(1)]).then("flood", 500, 900),
                choose("Congratulate the provinces", "Accept the false figures and plan next year with them.")
                    .does(&[Loyal(5), Now(Administration, -3), Now(FoodCapacity, -2)]).then("flood", 500, 900),
            ]),
        step("flood", "A Poisoned River", "warning",
            "A chemical works has poisoned a river, but the province did not inform the capital for nine days. A million people now depend on bottled water. Officials ask what the public should be told.",
            &[
                choose("Tell the public everything", "Report the accident and the delay on the evening news.")
                    .odds(68, Home, &[(Did("party_scales"), 8, "officials have been held to account")], &[Legit(9), Mood(Of::Civic, 7)], &[Unrest(6), Loyal(-4)]),
                choose("Clean the river, punish the secretary", "Pay for the repair and dismiss the responsible official.")
                    .pay(0, 12).does(&[Legit(4), Loyal(-3), Now(Administration, 1)]),
                choose("Censor the news", "Keep the accident out of the media, at the expense of public trust.")
                    .does(&[Loyal(3), Legit(-7), Mood(Of::Civic, -9), Mood(Of::Professionals, -5)]),
            ]),
    ]).again(12).driven(&[(Under(G::Administration, 72), 8)]),
    // ---- Monarchies --------------------------------------------------------------
    chain("crown_brothers", "The Ruling Family", System(CROWN), &[], &[
        step("tent", "The Question of Succession", "crown",
            "The ruler receives the family once a year in a desert camp. The meeting is informal, but every branch wants to know who will succeed to the throne. One brother has brought his six adult sons.",
            &[
                choose("Let a family council decide", "Allow the elders to choose the heir by secret ballot.")
                    .pay(25, 0).does(&[Heir(28), Legit(5), Loyal(-4)]).mark("crown_council").then("wedding", 600, 1000),
                choose("Name your son", "Settle the succession and risk the anger of your brothers.")
                    .odds(50, Circle, &[], &[Heir(30), Loyal(3)], &[Loyal(-12), Heir(10)]).mark("crown_son").then("wedding", 600, 1000),
                choose("Avoid the subject", "Keep the peace for now and leave the succession open.")
                    .does(&[Loyal(2), Heir(-8)]).then("wedding", 600, 1000),
            ]),
        step("wedding", "A Royal Wedding", "heart",
            "Two branches of the family that quarrelled in 1964 wish to unite through a marriage. Three thousand guests are expected. The wedding could end the dispute or reopen it.",
            &[
                choose("Celebrate with the whole city", "Hold a public feast that everyone can attend.")
                    .pay(5, 10).does(&[Loyal(8), Now(Approval, 3), Legit(3)]).then("cousin", 600, 1000),
                choose("Donate the money to a hospital", "Hold a small ceremony, as the bride has suggested.")
                    .does(&[Loyal(2), Legit(5), Now(Approval, 1)]).then("cousin", 600, 1000),
                choose("Settle the old claims first", "Make the marriage depend on an agreement over family property.")
                    .pay(10, 0).odds(55, Circle, &[(Did("crown_council"), 10, "the succession has been settled")], &[Loyal(11), Heir(6)], &[Loyal(-8)]).then("cousin", 600, 1000),
            ]),
        step("cousin", "A Prince Calls for Reform", "book",
            "A cousin at Oxford has published a pamphlet that calls for limits on royal power. It is widely discussed in the coffee houses of the capital. The interior minister asks how to respond.",
            &[
                choose("Give him a ministry", "Call him home and let him put his ideas into practice.")
                    .pay(15, 0).odds(58, Desk, &[(Did("crown_son"), -6, "he opposes the chosen heir")], &[Now(Administration, 3), Legit(6), Mood(Of::Civic, 7)], &[Loyal(-6)]),
                choose("Create an advisory council", "Allow a partly elected body to question the government.")
                    .pay(20, 0).does(&[Legit(8), Mood(Of::Civic, 8), Loyal(-7)]),
                choose("Let him continue", "Tolerate the pamphlet and take no further action.")
                    .does(&[Mood(Of::Civic, 1), Loyal(1)]),
            ]),
    ]).again(12),
    chain("crown_audience", "The Ruler's Audience", System(CROWN), &[Over(G::Course, 2)], &[
        step("well", "A Dispute over a Well", "scroll",
            "Every Tuesday any citizen may bring a request to the ruler. A herdsman has walked for eleven days to report that a prince has seized his well. The prince is present in the hall.",
            &[
                choose("Return the well", "Decide against the prince in front of everyone.")
                    .does(&[Legit(9), Loyal(-6), People(Folk::Farmers, 7)]).mark("crown_well").then("court", 500, 900),
                choose("Pay for a new well", "Help the herdsman without challenging the prince.")
                    .pay(0, 3).does(&[Legit(3), Now(Approval, 1)]).then("court", 500, 900),
                choose("Order an inquiry", "Delay the decision and protect the family's reputation.")
                    .does(&[Legit(-3), Loyal(3)]).then("court", 500, 900),
            ]),
        step("court", "Too Many Petitions", "gavel",
            "News of the audience has spread, and the queue now reaches the city gate. One ruler can no longer hear every case. The grand chamberlain suggests the appointment of judges.",
            &[
                choose("Create independent courts", "Apply written laws to subjects and princes alike.")
                    .pay(25, 6).odds(56, Desk, &[(Did("crown_well"), 10, "the well was returned to its owner")], &[Legit(11), Mood(Of::Business, 8), Now(Administration, 3), Loyal(-5)], &[Loyal(-8), Legit(2)]),
                choose("Hold two audiences a week", "Hear more people at the cost of time for other duties.")
                    .does(&[Legit(4), Now(Influence, -10), Now(Approval, 2)]),
                choose("Let the chamberlain choose", "Shorten the queue and invite favouritism and bribery.")
                    .does(&[Loyal(5), Legit(-6), Now(Administration, -1)]),
            ]),
    ]).again(12),
    // ---- Theocracies -------------------------------------------------------------
    chain("clergy_scholars", "Religion and Government", System(CLERGY), &[], &[
        step("letter", "A Letter from the Seminary", "book",
            "A respected scholar who taught many members of the government has written to you. He warns that people will blame religion for high prices if the clergy manage the economy. He asks for a reply.",
            &[
                choose("Visit him", "Listen to his criticism in person and win respect among scholars.")
                    .pay(10, 0).does(&[Mood(Of::Faith, 9), Legit(7), Loyal(-4)]).mark("clergy_heard").then("exam", 500, 900),
                choose("Reply in public", "Defend clerical rule in an open debate with the seminaries.")
                    .odds(52, Home, &[], &[Legit(5), Mood(Of::Faith, 5), Loyal(3)], &[Mood(Of::Faith, -7), Legit(-3)]).then("exam", 500, 900),
                choose("Place him under guard", "Silence him officially for his own protection.")
                    .does(&[Loyal(6), Mood(Of::Faith, -9), Legit(-6)]).then("exam", 500, 900),
            ]),
        step("exam", "The Rejected Candidates", "scales",
            "The council that examines election candidates has rejected eight hundred people, including a former minister. It gives insufficient commitment as the reason. The excluded groups demand a review.",
            &[
                choose("Admit all lawful candidates", "Exclude only those who are serving a sentence.")
                    .pay(20, 0).does(&[Legit(10), Mood(Of::Civic, 10), Loyal(-8), People(Folk::Students, 6)]).mark("clergy_ballot").then("friday", 600, 1000),
                choose("Restore the best-known candidates", "Readmit fifty names to reduce the criticism.")
                    .pay(10, 0).does(&[Legit(4), Loyal(-2), Mood(Of::Civic, 2)]).then("friday", 600, 1000),
                choose("Support the council", "Confirm its decisions and accept a less credible election.")
                    .does(&[Loyal(6), Legit(-6), Mood(Of::Civic, -7)]).then("friday", 600, 1000),
            ]),
        step("friday", "Fewer People at Prayer", "house",
            "A provincial preacher reports that fewer people attend Friday prayers. He writes that the young still believe but resent clergy who also hold public office. He asks for reform.",
            &[
                choose("Separate clergy and administration", "Require preachers to give up their government posts.")
                    .pay(25, 0).odds(54, Home, &[(Did("clergy_heard"), 12, "the leading scholar supports it")], &[Mood(Of::Faith, 9), Legit(9), Mood(Of::Civic, 7), Loyal(-4)], &[Loyal(-9)]),
                choose("Send the clergy to help the poor", "Assign preachers to flood zones and night shelters.")
                    .pay(0, 7).does(&[Mood(Of::Faith, 8), People(Folk::Precarious, 7), Legit(3)]),
                choose("Require officials to attend", "Fill the mosques through pressure rather than conviction.")
                    .does(&[Loyal(5), People(Folk::Believers, -5), Mood(Of::Civic, -7)]),
            ]).echo(&[(Did("clergy_ballot"), "The preacher adds that the open election has brought more people to public debates after prayers.")]),
    ]).again(12),
    chain("clergy_alms", "Religious Donations", System(CLERGY), &[Over(G::Course, 2)], &[
        step("box", "Accounts of the Shrines", "coins",
            "Believers donate large sums for orphans, the sick and the upkeep of shrines. A deputy has asked how the money is used. The first review found that nobody had a complete record.",
            &[
                choose("Publish the accounts", "Show all income and spending, against resistance from the administrators.")
                    .pay(15, 0).does(&[Legit(8), Mood(Of::Civic, 6), Loyal(-7), People(Folk::Believers, 5)]).mark("clergy_books").then("doctor", 500, 900),
                choose("Appoint an auditor", "Have the books checked without making them public.")
                    .odds(57, Desk, &[], &[Now(Cash, 12), Legit(3)], &[Loyal(-4), Legit(-2)]).won("doctor", 500, 900).lost("doctor", 300, 500),
                choose("Refuse to answer", "Protect the administrators at the expense of public trust.")
                    .does(&[Loyal(5), Legit(-5)]).then("doctor", 500, 900),
            ]),
        step("doctor", "The First Transplant", "medic",
            "A doctor wants to transplant a kidney from a dead man to save a young girl. The operation has never been performed in this country. She needs a religious ruling by tomorrow evening.",
            &[
                choose("Permit the operation", "Decide in favour of saving a life without waiting for the jurists.")
                    .does(&[Mood(Of::Professionals, 9), Legit(6), Science(50), Mood(Of::Faith, -2)]),
                choose("Convene the jurists overnight", "Seek a ruling that all schools of thought can accept.")
                    .pay(10, 0).odds(66, Home, &[(Did("clergy_books"), 6, "the council is trusted")], &[Mood(Of::Faith, 7), Mood(Of::Professionals, 7), Science(50), Now(Prestige, 4)], &[Mood(Of::Professionals, -6)]),
                choose("Order further study", "Postpone the ruling, which comes too late for the patient.")
                    .does(&[Mood(Of::Professionals, -8), Legit(-4), Mood(Of::Faith, 1)]),
            ]),
    ]).again(12),
    // ---- Military governments ----------------------------------------------------
    chain("junta_barracks", "Discontent in the Army", System(JUNTA), &[], &[
        step("pay", "A Protest by Junior Officers", "medal",
            "Thirty captains have refused their meals since Monday, while the generals continue to dine well. They have made no demands. The head of intelligence regards the silent protest as a warning of a coup.",
            &[
                choose("Meet the captains", "Listen to their complaints over a shared meal.")
                    .pay(5, 0).odds(64, Circle, &[], &[Loyal(10), Mood(Of::Security, 5)], &[Loyal(-6)]).mark("junta_ate").then("map", 400, 700),
                choose("Raise pay and end privileges", "Improve conditions for junior ranks and cut the generals' comforts.")
                    .pay(0, 14).does(&[Loyal(5), Mood(Of::Security, 7)]).then("map", 400, 700),
                choose("Transfer them separately", "Break up the group, which weakens units and spreads resentment.")
                    .does(&[Loyal(2), Now(Readiness, -4), Mood(Of::Security, -5)]).then("map", 400, 700),
            ]),
        step("map", "Officers in Civil Office", "map",
            "Colonels have governed the provinces since the takeover. One of them runs his hospitals and finances well, while the others are jealous of his success. The government must decide who should administer the country.",
            &[
                choose("Promote the successful colonel", "Put him in charge of all provincial administration.")
                    .pay(15, 0).does(&[Now(Administration, 5), Loyal(-6), Legit(5)]).mark("junta_cardigan").then("cadet", 500, 900),
                choose("Restore civilian officials", "Replace the colonels with trained administrators.")
                    .pay(20, 0).odds(55, Desk, &[], &[Now(Administration, 6), Legit(6), Mood(Of::CivilService, 8)], &[Loyal(-9)]).then("cadet", 500, 900),
                choose("Return him to military duty", "Please his rivals and lose a capable administrator.")
                    .does(&[Loyal(5), Now(Administration, -2), Legit(-3)]).then("cadet", 500, 900),
            ]),
        step("cadet", "A Question at the Academy", "graduation",
            "During your visit to the military academy, a cadet asks what the army is meant to defend while it also governs the country. The commandant is alarmed. The other cadets wait for your answer.",
            &[
                choose("Admit your own doubts", "Answer honestly and encourage debate among young officers.")
                    .odds(60, Home, &[(Did("junta_ate"), 8, "the young officers trust you")], &[Legit(9), Mood(Of::Civic, 6), Heir(8)], &[Loyal(-7)]),
                choose("Set a date for civilian rule", "Announce the year in which the army will give up power.")
                    .pay(20, 0).does(&[Legit(12), With("all", 2), Loyal(-11), Mood(Of::Civic, 10)]),
                choose("Say that it defends the nation", "Give a brief answer and avoid the subject.")
                    .does(&[Loyal(3), Mood(Of::Security, 2)]),
            ]).echo(&[(Did("junta_cardigan"), "Several cadets say that they admire the colonel who reformed the provinces.")]),
    ]).again(12),
    chain("junta_emergency", "Emergency Rule", System(JUNTA), &[Over(G::Course, 1)], &[
        step("curfew", "The Curfew", "clock",
            "A curfew introduced for two weeks has now lasted for years. Bakers, shops and factories cannot open on time. A baker has presented figures on the losses and asks for permission to work at night.",
            &[
                choose("Lift the curfew", "Restore free movement and trade, although the security forces object.")
                    .does(&[Legit(7), Now(Approval, 4), Mood(Of::Security, -7), For(Income, 7, 1500), Unrest(2)]).mark("junta_night").then("court", 500, 900),
                choose("Issue permits for some workers", "Exempt bakers, nurses and drivers, with a risk of misuse.")
                    .does(&[Now(Approval, 1), For(Income, 3, 1200), Now(Administration, -1)]).then("court", 500, 900),
                choose("Keep the curfew", "Put security first and accept the economic cost.")
                    .does(&[Mood(Of::Security, 5), Now(Approval, -2), Loyal(3)]).then("court", 500, 900),
            ]),
        step("court", "A Judge Defies the Army", "gavel",
            "A judge has ruled that a prisoner held by the army must be released. She has brought the ruling to the ministry herself and expects to be arrested. Lawyers and officers are watching the case closely.",
            &[
                choose("Release the prisoner", "Obey the court and guarantee the judge's safety.")
                    .odds(70, Circle, &[(Did("junta_night"), 5, "the end of the curfew caused no unrest")], &[Legit(10), Mood(Of::Civic, 9), Mood(Of::Professionals, 6)], &[Loyal(-8), Legit(4)]),
                choose("Appeal against the ruling", "Refer the case to a higher court that rarely meets.")
                    .does(&[Legit(2), Loyal(1)]),
                choose("Arrest the judge", "Assert military authority and destroy trust in the courts.")
                    .does(&[Loyal(6), Legit(-9), Mood(Of::Civic, -10), Mood(Of::Professionals, -8), Infamy(3)]),
            ]),
    ]).again(12),
    // ---- Personal rule -----------------------------------------------------------
    chain("person_mirror", "The Leader's Isolation", System(PERSON), &[], &[
        step("report", "A Hidden Report", "eye",
            "You have received only good news for years. An unsigned report now reveals that an important northern bridge, which you opened yourself, has been closed since spring. Officials had kept this from you.",
            &[
                choose("Reward honest reporting", "Encourage officials to report problems without fear.")
                    .pay(5, 0).does(&[Now(Administration, 4), Legit(3), Loyal(-3)]).mark("person_truth").then("statue", 400, 800),
                choose("Inspect the bridge in person", "Travel unannounced and speak to the people there.")
                    .odds(62, Luck, &[], &[Now(Administration, 3), Now(Approval, 3), Legit(4)], &[Loyal(-6)]).mark("person_truth").then("statue", 400, 800),
                choose("Find the author", "Punish the unwelcome report and discourage others.")
                    .does(&[Loyal(6), Now(Administration, -3)]).then("statue", 400, 800),
            ]),
        step("statue", "A Statue of the Leader", "trophy",
            "A committee plans a giant bronze statue for your birthday. The sculptor points out that the same money would pay for eleven water pumps in dry villages. He asks for your decision.",
            &[
                choose("Build the water pumps", "Use the money to improve harvests, to the committee's regret.")
                    .does(&[Now(FoodCapacity, 5), Legit(6), People(Folk::Farmers, 6), Loyal(-3)]).then("chair", 500, 900),
                choose("Build the statue", "Strengthen the personal cult at a high price.")
                    .pay(0, 14).does(&[Loyal(8), Now(Prestige, 1), Legit(-3)]).then("chair", 500, 900),
                choose("Hold a song contest", "Choose a cheaper celebration with public participation.")
                    .does(&[Loyal(2), Now(Approval, 1)]).then("chair", 500, 900),
            ]),
        step("chair", "The Question of a Successor", "crown",
            "No plan exists for the time after your rule. The protocol officer has cautiously placed a seat for a deputy in the conference room. The ministers are waiting to see who may use it.",
            &[
                choose("Name a successor", "Settle the question and risk the anger of those passed over.")
                    .pay(20, 0).odds(54, Circle, &[(Did("person_truth"), 8, "you receive honest reports")], &[Heir(32), Loyal(3), Legit(4)], &[Heir(15), Loyal(-12)]),
                choose("Let a council decide", "Give senior officials a collective role in the succession.")
                    .pay(10, 0).does(&[Heir(15), Loyal(-4), Now(EliteSupport, 5)]),
                choose("Remove the seat", "Leave the question open and prevent any rival from emerging.")
                    .does(&[Loyal(3), Heir(-10)]),
            ]),
    ]).again(12),
    chain("person_court", "Corruption in the Inner Circle", System(PERSON), &[Over(G::Course, 2)], &[
        step("birthday", "A Relative's Bank", "vault",
            "Your brother-in-law has founded a bank and holds every import licence for sugar. The price of sugar has doubled, and people joke openly about the family. The interior minister asks what to do.",
            &[
                choose("Close the bank", "End the monopoly and accept a conflict with the family.")
                    .pay(15, 0).does(&[Legit(9), Now(Approval, 3), Loyal(-9), For(Income, 8, 1500)]).mark("person_strict").then("guard", 500, 900),
                choose("Make him repay half", "Recover some money and let him continue in business.")
                    .does(&[Now(Cash, 15), Loyal(-3), Legit(1)]).then("guard", 500, 900),
                choose("Take no action", "Protect the family while sugar prices keep rising.")
                    .does(&[Loyal(6), Legit(-5), For(Income, -6, 1200)]).then("guard", 500, 900),
            ]),
        step("guard", "Rival Security Services", "shield",
            "One security service guards you against the army, and another watches the guards. Last night the two services arrested each other's officers. Their rivalry now threatens public order.",
            &[
                choose("Unite the services", "Create one command under the law and risk a revolt.")
                    .pay(20, 0).odds(50, Circle, &[(Did("person_strict"), 8, "nobody is above the law any longer")], &[Now(Readiness, 8), Now(Administration, 3), Legit(4)], &[Loyal(-13)]),
                choose("Keep them separate", "Divide their duties more clearly and preserve the balance.")
                    .pay(5, 5).does(&[Loyal(6), Now(Readiness, -2)]),
                choose("Create another service", "Add a further agency to supervise the others.")
                    .does(&[Loyal(4), Now(Administration, -2), Mood(Of::Security, -3)]),
            ]),
    ]).again(12),
    // ---- Every closed system ------------------------------------------------------
    chain("closed_joke", "Limits on Free Speech", System(CLOSED), &[], &[
        step("stage", "A Joke on Television", "megaphone",
            "A comedian on state television has read the weather forecast in the style of a war bulletin. The audience laughed for eleven seconds. The head of broadcasting has offered to resign and awaits your decision.",
            &[
                choose("Give him a weekly programme", "Allow some satire, against the advice of loyal officials.")
                    .pay(10, 0).does(&[Legit(6), Now(Approval, 3), Mood(Of::Civic, 6), Loyal(-5)]).mark("closed_laughter").then("copy", 400, 800),
                choose("Delete the recording", "Refuse the resignation and act as if nothing had happened.")
                    .does(&[Loyal(1), Legit(-1)]).then("copy", 400, 800),
                choose("Move him to the weather service", "Remove him from the stage as a warning to others.")
                    .does(&[Loyal(4), Mood(Of::Civic, -6), Now(Approval, -1)]).then("copy", 400, 800),
            ]),
        step("copy", "An Underground Newspaper", "newspaper",
            "A handwritten newspaper is passed secretly from person to person. It reports prices, bus times and streets without water. Even the supply ministry uses it, because it is more accurate than official reports.",
            &[
                choose("Legalise the newspaper", "Allow it to be printed and sold openly.")
                    .pay(15, 0).odds(60, Home, &[(Did("closed_laughter"), 10, "people have lost some of their fear")], &[Legit(8), Mood(Of::Civic, 9), Now(Administration, 2)], &[Unrest(5), Loyal(-6)]).mark("closed_paper").then("square", 500, 900),
                choose("Repair the streets it names", "Solve the reported problems without recognising the newspaper.")
                    .pay(0, 9).does(&[Now(Approval, 3), Legit(3), Loyal(-1)]).then("square", 500, 900),
                choose("Register every typewriter", "Try to trace the authors with a large bureaucratic effort.")
                    .does(&[Loyal(5), Now(Administration, -3), Mood(Of::Civic, -8)]).then("square", 500, 900),
            ]),
        step("square", "A Silent Protest", "people",
            "About two hundred people gather in the main square every evening. They carry no banners and make no demands. The police chief says that no law forbids them to stand there.",
            &[
                choose("Speak with the protesters", "Go to the square and ask about their concerns.")
                    .odds(58, Home, &[(Did("closed_paper"), 10, "the legal newspaper showed goodwill")], &[Legit(11), Now(Approval, 4), Unrest(-5)], &[Loyal(-8), Unrest(4)]),
                choose("Tolerate the protest", "Put up benches and let the gathering continue.")
                    .pay(5, 2).does(&[Unrest(-3), Legit(2), Mood(Of::Security, -3)]),
                choose("Ban silent gatherings", "Clear the square with a new law and spread fear.")
                    .does(&[Loyal(6), Unrest(-4), Legit(-8), Mood(Of::Civic, -8), Infamy(2)]),
            ]),
    ]).again(12),
    chain("closed_list", "The Missing Prisoners", System(CLOSED), &[Over(G::Course, 4)], &[
        step("mothers", "The Mothers at the Ministry", "scroll",
            "Nineteen women come to the justice ministry every Thursday and ask about their imprisoned sons. A porter has kept his own list of the names for years. It differs from the official register.",
            &[
                choose("Compare the two lists", "Check every case and correct the official register.")
                    .pay(15, 0).does(&[Legit(8), Now(Administration, 2), Loyal(-6), Mood(Of::Professionals, 5)]).mark("closed_names").then("amnesty", 500, 900),
                choose("Allow visits", "Let the women see prisoners for one hour each week.")
                    .does(&[Legit(3), Mood(Of::Faith, 4), Loyal(-2)]).then("amnesty", 500, 900),
                choose("Transfer the porter", "Remove the witness and leave the women without an answer.")
                    .does(&[Loyal(4), Legit(-6), Mood(Of::Civic, -5)]).then("amnesty", 500, 900),
            ]),
        step("amnesty", "The Holiday Amnesty", "heart",
            "An amnesty for minor offenders is customary on the national holiday. This year's draft also contains eighty political prisoners. The security service objects, and three embassies are asking about the decision.",
            &[
                choose("Release all eighty", "Free every political prisoner, against the security service's advice.")
                    .pay(20, 0).does(&[Legit(9), Now(Prestige, 4), With("all", 2), Loyal(-9), Mood(Of::Civic, 10)]).mark("closed_released").then("teacher", 600, 1000),
                choose("Release the less prominent", "Free those who are unlikely to lead an opposition.")
                    .does(&[Legit(3), Loyal(-2), With("all", 1)]).then("teacher", 600, 1000),
                choose("Free only ordinary offenders", "Keep the political prisoners in custody, as in earlier years.")
                    .does(&[Loyal(5), Legit(-4), Now(Prestige, -2)]).then("teacher", 600, 1000),
            ]),
        step("teacher", "A Gap in the History Book", "book",
            "A new school textbook leaves out years of political persecution. A twelve-year-old girl has asked her teacher about them, because her grandfather was among the victims. The question has reached the ministry.",
            &[
                choose("Publish the missing chapter", "Teach every pupil about the persecution and accept a painful debate.")
                    .pay(20, 3).odds(56, Home, &[(Did("closed_names"), 8, "the prisoner lists have been checked"), (Did("closed_released"), 6, "released prisoners can testify")], &[Legit(12), Mood(Of::Civic, 8), Mood(Of::Professionals, 7)], &[Loyal(-10), Unrest(4)]),
                choose("Open the archive to scholars", "Allow research by appointment before changing the textbook.")
                    .pay(10, 0).does(&[Legit(5), Science(30), Loyal(-3), Mood(Of::Professionals, 5)]),
                choose("Refuse to answer", "Keep the period out of schools and public discussion.")
                    .does(&[Loyal(4), Legit(-6), Mood(Of::Professionals, -5)]),
            ]).echo(&[(Did("closed_released"), "Her grandfather is one of the eighty prisoners who were released.")]),
    ]).again(12),
];
