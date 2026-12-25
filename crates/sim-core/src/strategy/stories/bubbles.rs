//! Cards about share and house prices. `bubble_run` decides when they arrive; what an
//! answer does to prices stands in its table of answers.
use super::Chain;
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("share_crash", "Share Prices Collapse", World, &[], &[
        step("fall", "Share Prices Collapse", "chart",
            "Share prices have lost more than a third of their value within weeks. Households and pension funds have lost savings, and companies that lived on new share issues cannot pay their suppliers. The finance ministry has prepared three responses.",
            &[
                choose("Bring public works forward", "Orders for roads and schools replace part of the lost private investment.")
                    .pay(0, 20).does(&[For(Income, 8, 720), Mood(Of::Labour, 4)]).then("accounts", 120, 240),
                choose("Lend to companies that cannot pay suppliers", "State loans against security. Some of the companies will fail in spite of them.")
                    .pay(5, 12).odds(58, Desk, &[(Under(G::Debt, 50), 8, "the state itself owes little")], &[For(Income, 9, 600), Mood(Of::Business, 5)], &[Mood(Of::Civic, -4), Legit(-2)]).then("accounts", 120, 240),
                choose("Leave losses with investors", "No public money. Bankruptcies are settled by the courts.")
                    .does(&[For(Income, -5, 360), Legit(1)]).then("accounts", 120, 240),
            ]),
        step("accounts", "Companies Reported False Profits", "search",
            "Auditors have found that several failed companies reported profits they never made. Small investors demand compensation, and the stock exchange asks to investigate its own members.",
            &[
                choose("Set up an independent accounting inspectorate", "Auditors are licensed and may no longer advise the companies they inspect.")
                    .pay(15, 4).does(&[Legit(5), Now(Administration, 1), Mood(Of::Business, -5)]),
                choose("Prosecute directors who signed false accounts", "Cases of this kind take years, and evidence is often incomplete.")
                    .pay(5, 0).odds(55, Desk, &[], &[Legit(6), Mood(Of::Civic, 5)], &[Legit(-3), Mood(Of::Business, -4)]),
                choose("Leave the inquiry to the stock exchange", "The exchange publishes a report and a voluntary code.")
                    .does(&[Mood(Of::Business, 3), Legit(-3)]),
            ]),
    ]).again(3),
    chain("homes_warning", "House Prices and Bank Lending", World, &[], &[
        step("loans", "House Prices Outrun Wages", "house",
            "House prices are rising much faster than wages, and banks lend a growing share of their money against homes. The central bank warns that a fall in prices would leave many families owing more than their house is worth, and banks short of capital.",
            &[
                choose("Limit loans to a multiple of income", "Banks may no longer finance the whole price. First-time buyers will wait longer.")
                    .pay(15, 0).does(&[Mood(Of::Business, -5), Votes(-3), For(Income, -4, 540)]).mark("bubble_limits").then("review", 360, 600),
                choose("Subsidise the building of new homes", "More homes ease the shortage behind part of the rise. It takes about two years.")
                    .pay(5, 22).does(&[Mood(Of::Labour, 5), People(Folk::Workers, 4)]).then("review", 360, 600),
                choose("Extend tax relief on mortgage interest", "Buyers welcome it. Most of the relief is passed on in higher prices.")
                    .does(&[Now(Approval, 3), Now(Cash, -8)]).then("review", 360, 600),
                choose("Take no action", "The banks say that their loans are sound.")
                    .does(&[Mood(Of::Business, 2)]).then("review", 360, 600),
            ]),
        step("review", "Review of Mortgage Lending", "bank",
            "The central bank has reviewed mortgage lending. It asks whether banks should hold more capital against home loans. The banks argue that this would make loans dearer and slow the building trade.",
            &[
                choose("Require more capital against home loans", "Banks can absorb larger losses. Loans become slightly dearer.")
                    .pay(10, 0).does(&[Now(Administration, 1), Mood(Of::Business, -4), For(Income, -3, 540)]),
                choose("Keep the present rules", "The review is published without new requirements.")
                    .does(&[Mood(Of::Professionals, -1)]),
                choose("Relax the rules for smaller banks", "Smaller banks may lend more against the same capital.")
                    .does(&[Mood(Of::Business, 4), For(Income, 4, 360), Legit(-2)]),
            ]).echo(&[(Did("bubble_limits"), "The limits on loans have held, and lending has slowed.")]),
    ]).again(3),
];
