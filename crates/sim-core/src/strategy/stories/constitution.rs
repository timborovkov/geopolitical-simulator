//! Stories of a constitution in motion: preparing an opening or a seizure of power, a
//! succession, and a country without a parliament. They begin only where the campaign has
//! brought a government to that point.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("order_opening", "Preparing free elections", System(CLOSED), &[Opening], &[
        step("officers", "Officers ask for assurances", "shield",
            "The chiefs of the army and the security service have asked for a meeting. They want to know what will happen to their pensions, their companies and the files on past arrests once an elected government takes over. They have not made a threat. They have asked for an answer in writing.",
            &[
                choose("Promise that nobody will be put on trial", "Families of the victims protest, and officers stop working against the plan.")
                    .does(&[Loyal(6), Mood(Of::Security, 8), Legit(-4), Mood(Of::Civic, -6)]).mark("order_amnesty").then("rolls", 150, 400),
                choose("Offer pensions, but no protection from the courts", "It costs money every year and settles only half of the question.")
                    .pay(20, 6).does(&[Mood(Of::Security, 3), Legit(2)]).then("rolls", 150, 400),
                choose("Give no assurances", "The law will apply to everybody. Some officers begin to meet without you.")
                    .does(&[Mood(Of::Security, -9), Loyal(-7), Legit(5), Mood(Of::Civic, 5)]).then("rolls", 150, 400),
            ]),
        step("rolls", "The first list of voters", "users",
            "The election office has presented the first register of voters. Two provinces are badly covered, and people who fled abroad are missing. Correcting the lists takes months. Opposition groups say that a delay would be the old trick, and observers from abroad ask to be admitted.",
            &[
                choose("Correct the lists and admit observers", "The date moves by some months. The reasons are published in full.")
                    .pay(20, 4).odds(64, Desk, &[], &[Legit(7), With("all", 2)], &[Legit(1), Unrest(4)]),
                choose("Keep to the date", "The lists have gaps, and everybody knows where they are.")
                    .odds(50, Home, &[(Did("order_amnesty"), 8, "officers have no reason to interfere")], &[Legit(4), Unrest(-3)], &[Legit(-5), Unrest(6)]),
                choose("Leave the exiles out", "Your own officials are relieved. Governments that host the exiles object.")
                    .does(&[Loyal(3), Legit(-5), With("all", -2)]),
            ]),
    ]).again(8).driven(&[(Opening, 60)]),
    chain("order_closing", "Resistance to a new order", System(ANY), &[Closing], &[
        step("judge", "The highest court asks questions", "gavel",
            "The highest judges have sent a letter. They have heard of plans to change the constitution without the procedure it lays down, and they ask the government to confirm that this is untrue. The letter has already reached two newspapers. Lawyers in several cities have announced a day of protest.",
            &[
                choose("Answer that the constitution will be respected", "Your supporters are confused, and the judges keep the reply.")
                    .does(&[Legit(4), Loyal(-4), Mood(Of::Professionals, 4)]).then("strike", 90, 240),
                choose("Send the judges into early retirement", "The court is quiet for the moment. Every lawyer in the country knows why.")
                    .pay(15, 0).does(&[Legit(-10), Mood(Of::Professionals, -10), Mood(Of::Civic, -8), With("all", -3)]).mark("order_judges").then("strike", 90, 240),
                choose("Do not answer", "The letter is printed with a blank space beneath it.")
                    .does(&[Legit(-3), Mood(Of::Civic, -3)]).then("strike", 90, 240),
            ]),
        step("strike", "A general strike is called", "hand_fist",
            "Unions, students and several church leaders have called a general strike against the planned change. Trains and ports are expected to stop. The interior minister asks whether the police may clear the squares. In a similar case a neighbouring government lost control within a week.",
            &[
                choose("Allow the strike and talk to its leaders", "The country stands still for two days. Nobody is hurt.")
                    .does(&[Now(Approval, -2), Unrest(-4), Legit(3), Loyal(-4)]),
                choose("Clear the squares", "People are injured, and some will die. The pictures are seen abroad on the same evening.")
                    .odds(42, Force, &[(Did("order_judges"), -8, "no court is left to calm people")], &[Unrest(-7), Legit(-9), Infamy(5), Mood(Of::Civic, -12)], &[Unrest(14), Legit(-14), Infamy(7), Mood(Of::Civic, -14)]),
                choose("Raise wages in transport and the ports", "The largest unions step back. The students stay.")
                    .pay(15, 14).does(&[Unrest(-5), Mood(Of::Labour, 5), Legit(-1)]),
            ]),
    ]).again(8).driven(&[(Closing, 60)]),
    chain("order_crown", "Doubts about the succession", System(ANY), &[Throne], &[
        step("heir", "A report about the heir", "crown",
            "A newspaper has published an account of the private debts of the first in line for the crown. Parts of it are true. The court asks the government to help, while some members of the family let it be known that they would be better prepared for the office.",
            &[
                choose("Publish the accounts of the court", "Every year from now on. The debts turn out to be large, but not criminal.")
                    .pay(10, 0).does(&[Legit(4), Mood(Of::Faith, -3), Mood(Of::Professionals, 3)]).mark("order_accounts").then("duties", 400, 800),
                choose("Pay the debts quietly", "The matter disappears, unless somebody asks where the money came from.")
                    .pay(10, 1).odds(55, Luck, &[], &[Mood(Of::Faith, 3)], &[Legit(-7), Now(Approval, -3)]).then("duties", 400, 800),
                choose("Leave it to the family", "The family does not agree, and it does so in public.")
                    .does(&[Legit(-3), Mood(Of::Faith, -3)]).then("duties", 400, 800),
            ]),
        step("duties", "The heir asks for public duties", "user",
            "The heir would like to open hospitals, visit the regions and speak about unemployment. Officials point out that speeches about unemployment are political. The last speech was kinder to the unemployed than to the ministry responsible for them.",
            &[
                choose("Agree on duties and a common text", "Few people remember the speeches. Many remember the visits.")
                    .pay(15, 0).does(&[Now(Approval, 1), Mood(Of::Faith, 4)]),
                choose("Allow the heir to speak freely", "The next speech is about housing, and the minister hears it on the radio.")
                    .odds(52, Home, &[(Did("order_accounts"), 8, "the court has shown its accounts")], &[Legit(4), Mood(Of::Faith, 4)], &[Now(Approval, -2), Legit(-2)]),
                choose("Decline", "The heir stays at home, and people ask what the office is for.")
                    .does(&[Mood(Of::Faith, -4), Legit(-1)]),
            ]),
    ]).again(12).driven(&[(Throne, 4)]),
    chain("order_interim", "A country without a parliament", System(ANY), &[NoVote], &[
        step("budget", "Nobody can approve the budget", "scroll",
            "There is no elected parliament to pass the budget. The finance ministry has prepared a decree instead. Lenders ask who will be bound by it, the governors ask who will hear their complaints, and three former parties have issued a joint statement for the first time in years.",
            &[
                choose("Publish the budget and hear objections", "Former deputies, mayors and unions send four hundred pages. Some of them are useful.")
                    .pay(15, 0).does(&[Legit(5), Unrest(-2), Loyal(-2)]).mark("order_hearing").then("parties", 120, 300),
                choose("Sign the decree", "Salaries are paid on time. The joint statement grows longer.")
                    .does(&[Legit(-4), Loyal(2)]).then("parties", 120, 300),
                choose("Extend last year's budget", "It avoids a quarrel, and the new schools stay on paper.")
                    .does(&[Now(Administration, -2), Now(Approval, -1)]).then("parties", 120, 300),
            ]),
        step("parties", "The parties want to meet", "users_three",
            "The former parties have asked for permission to hold their congresses. Under the present rules any gathering of more than fifty people needs a permit. The police expect several thousand. Two of the party leaders are still under house arrest.",
            &[
                choose("Release the leaders and allow the congresses", "They criticise the government for two days, and on the third they discuss lists of candidates.")
                    .does(&[Legit(6), Unrest(-4), Loyal(-6), Mood(Of::Civic, 7)]),
                choose("Allow small meetings with permits", "The permits arrive late, but they arrive.")
                    .odds(54, Desk, &[(Did("order_hearing"), 10, "they were heard before")], &[Legit(2), Unrest(-2)], &[Unrest(4), Legit(-2)]),
                choose("Refuse", "The congresses take place in private houses. The guest lists reach you, and also the newspapers abroad.")
                    .does(&[Loyal(3), Legit(-5), Unrest(5), Mood(Of::Civic, -7)]),
            ]),
    ]).again(5).driven(&[(NoVote, 40)]),
];
