# Stories

Stories are chains of decisions in the [grand-strategy campaign](grand-strategy.md) whose earlier
answers matter months or years later. They use the same decision cards, orders and effects as every
other event. The tables live in `crates/sim-core/src/strategy/stories/`.

## Background and fiction

The situation a national story grows out of is well-known background about the country around
1 January 2000: an economy that leans on oil, a population that ages, a border that is disputed.
**Everything that happens in a story is invented**, and so is every price, chance and effect. No story
retells an event after that date, names a person, company, party or armed group, or claims to be a
forecast. The background is general knowledge; no source is cited for it, and it adds no historical
fact to the data packs.

Land that is disputed is described neutrally. Crimea is Ukrainian, and the fleet in Sevastopol is
there on a lease. Kashmir is "claimed by both", and Taiwan and the two Koreas take their own decisions
in the text. Attacks are never attributed to a real group, a religion or a people.

Three dated events of the pack no longer appear, because they replayed disasters nobody could
foresee on 1 January 2000 on their real dates: `september`, `epidemic` and `tsunami`. Shared stories
of the same kind replace them, with causes and without a date. The pack itself is unchanged.

## How a story runs

- **Causes.** Each month a government with little on its plate may start living through another
  story. Which ones can begin, and how likely they are, depends on the simulated world: energy, prices,
  tension, disputes, approval, years in office. The rest is a seeded roll, so the same story comes at a
  different time in another campaign, or not at all.
- **Chapters.** An answer sets the next chapter months or years ahead. Later chapters remember
  earlier choices, in their text and in their odds.
- **Answers.** Two to four per card. The card shows the price, every certain effect, the chance of a
  gamble with the reasons for it, and what each outcome brings. At least one answer costs neither money
  nor influence. If nobody answers, the staff choose the last free one, and the card says which it is.
- **Systems of rule.** Some answers exist only for elected governments, others only for closed ones.
  Stories about one system end when that system does.
- **World stories.** One story can reach every government within a few weeks, at most once in
  eighteen months. Only the player's answer moves world tension and disputes.
- **Other governments** live through the same stories and pay the same prices. They weigh an answer
  by what it does for them now: cautious cabinets avoid gambles, shaky ones look after order first,
  poor ones count the money.

### Pace

A story or recurring occasion comes only if fewer than four cards came in the last 365 days, and at
least 80 days after the last card. In war or crisis the limits are
two cards and 170 days. The few dated occasions of the early years can come on top. A national story
is told once per campaign. A shared one rests for at least nine years.

## The stories

| Belongs to | Stories |
|---|---|
| United Kingdom | The Railways; The Pound and the Continent; The Last Easy Oil; Four Nations, One Kingdom; The Waiting List* |
| United States | What to Do with a Surplus; Cheap Gasoline; The Town the Factory Left; The Bill in the Envelope; The Machines on the Night Shift* |
| France | Thirty-Five Hours; The Other Side of the Ring Road; The Nuclear Bargain; Old Friends in Africa; The Age of Sixty* |
| Germany | The Eastern Bill; Four Million Letters; The Valve in the Snow; The Switch; Empty Classrooms* |
| Russia | The Men Who Bought Everything; The Mountains; The Neighbour's Valve; Villages Without Children; A Fleet in Someone Else's Harbour*; The Curse of Good Years* |
| China | The Door to the World; The Iron Rice Bowl; The Floating People; The Strait; Old Before Rich* |
| India | The Monsoon Wager; The Wire on the Pole; The Valley Between; The World's Night Shift; Ten Million New Neighbours* |
| Japan | The Ledger of the Living Dead; The Ninth Article; An Island Without Oil; The Bell at Eight* |
| Brazil | The Land Question; The Arc of Fire; Waiting for Rain; Visitors from Washington; The City on the Hill* |
| South Africa | The Long Queue at the Clinic; The Reserve Margin; The Deep Shafts; A Farm Called Welgevonden; Across the Limpopo* |
| Saudi Arabia | The Budget in Barrels; Half the Country Is Under Twenty; Wheat in the Desert; The Guests; After Oil* |
| Iran | The Newspaper Kiosk; Petrol Cheaper Than Water; The Salt Lake; The Foundations; The Departure Lounge* |
| Cuba | Two Currencies; The Last Harvest; Ninety Miles; Those Who Were Not There* |
| North Korea | After the Hunger; The Market Behind the Station; The Zone at the Border; The Dial That Turns* |
| Myanmar | Ceasefire Country; The Closed Campus; Two Neighbours, One Pipe; Soldiers in Suits* |
| Elected governments | The Honeymoon Is Over; The Fourth Estate; The Third Candidate |
| Single-party states | The Congress; The Numbers Are Excellent |
| Monarchies | A Matter of the Family; The Open Door |
| Theocracies | The Scholars Disagree; The Poor-Box |
| Military governments | The Officers' Mess; Temporary Measures |
| Personal rule | The Hall of Mirrors; The Court |
| Any government | A Morning in the Capital; The State of Your Health*; The River Is Rising; The Locked Archive; The Bridge That Needs a Name |
| The whole world | The Day the Tills Stood Still; The Tap and the Tanker; The New Fever; The Next Big Thing; The Ground Moved; People on the Road; The Summit on the Weather; The Price of Bread |

Stories marked * begin only in later years.

## Later agendas

The pack's agenda tree fills ten to fifteen years. Two later branches of three agendas for each
power, one at home and one abroad, and six common ones extend it to more than twenty. They follow the
same rules and prices as the last tier of the original tree.

## Measuring

`cargo run --release -p sim-core --example story_pace -- YEARS SEEDS CODE...` plays idle
campaigns that answer every card and prints how many cards came, how many were different and how the
world fared. Set `STORY_LIST=1` to list them.

One game with seed 2000 for each of five governments (United States, Russia, India, Saudi Arabia and
Cuba), before and after stories were added:

| Measured | 10 years before | 10 years now | 30 years before | 30 years now |
|---|---|---|---|---|
| Cards | 64 | 32–36 | 178 | 86–100 |
| Different cards | 24–27 | 32–36 | 25–28 | 69–77 |
| Closest repeat | 435–525 days | none | 405–480 days | 3210–4616 days |

These are single idle campaigns, not limits. Average approval, output, cash and debt stay close to
their earlier values. World tension runs a few points higher over the first ten years.

## Limits

- Consequences go through existing systems. A story does not create provinces, laws, people or
  organisations that the rest of the game knows about.
- Stories about a nuclear programme are left out here on purpose.
- Smaller states have no stories of their own.
