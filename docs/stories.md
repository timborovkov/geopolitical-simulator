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

Four dated events of the pack no longer appear, because they replayed crises on their real dates:
`dotcom`, `september`, `epidemic` and `tsunami`. Shared stories of the same kind replace them, with
causes and without a date. The pack itself is unchanged; see
[the world of 1 January 2000](start-of-2000.md).

## How a story runs

- **Causes.** Each month a government with little on its plate may start living through another
  story. Which ones can begin, and how likely they are, depends on the simulated world: energy, prices,
  tension, disputes, approval, years in office, and how much this government has already done (one
  point for every three focuses finished or stories concluded). The calendar plays no part. The rest is a seeded roll, so the same story comes at a
  different time in another campaign, or not at all.
- **The kind of country.** A story belongs to one country, to a kind of place, to a kind of society or to
  anybody. Places are coasts, mountains, deserts, crops and neighbourhoods; a list names the countries.
  Societies are poor or rich, small or large, mostly rural, oil producers, monarchies, one-party states and
  so on, as the country is today, so a reform or a boom closes some stories and opens others. National
  stories weigh 8, local ones 7, those of a society 5 and general ones 2. A new story weighs four times as
  much as one told before. While a new story about this kind of country could begin, general and repeated
  ones have a sixth of their weight.
- **Differences between campaigns.** Every country also has a fixed taste, from 1 to 6, for every story and
  occasional event. It depends on the seed, so two similar countries, or one country in two campaigns, meet
  different stories in a different order.
- **Memory.** When one government in twelve is living through a shared story, or did so in the last two
  years, no other computer government starts it, and it is a third as likely for you. The same holds
  for occasional events within a year.
- **Occasional events** of the pack also need a fitting country, and some are told differently: a
  scandal is a newspaper report where the press is free and a private letter where it is not. Words written
  for a narrower kind of country are more likely to be used, and an event waits when a chapter of a story is
  due within 75 days.
- **Chapters.** An answer sets the next chapter months or years ahead. Later chapters remember
  earlier choices, in their text and in their odds.
- **Answers.** Two to four per card. The card shows the price, every certain effect, the chance of a
  gamble with the reasons for it, and what each outcome brings. At least one answer costs neither money
  nor influence. If nobody answers, the staff choose the last free one, and the card says which it is.
- **Systems of rule.** Some answers exist only for elected governments, others only for closed ones.
  Stories about one system end when that system does.
- **Price stories.** A crash of share or house prices is never drawn by lot. It needs a
  [bubble](price-bubbles.md) that a government has let grow.
- **World stories.** One story can reach many governments within a few weeks, at most once in
  eighteen months. It asks only those it concerns: a wave asks its own region and possible donors, a food
  crisis asks poor countries and grain producers. The others read about it in the chronicle. Only the player's answer moves world tension and disputes.
- **Other governments** live through the same stories and pay the same prices. They weigh an answer
  by what it does for them now: cautious cabinets avoid gambles, shaky ones look after order first,
  poor ones count the money.

### Awaited occasions

Three occasions were already being prepared on 1 January 2000: the summit of the United Nations, the
notes and coins of the European currency union, and the games in Athens. They have no date. Each month
adds preparation, more in good conditions than in bad ones, and the occasion takes place when the
preparation is complete. High world tension holds up the summit, a banking panic or the end of the
union holds up the currency, and trouble or an empty treasury in Greece holds up the games. The points
needed and the speed are authored.

### Pace

A story or recurring occasion comes only if fewer than four cards came in the last 365 days, and at
least 80 days after the last card. In war or crisis the limits are
two cards and 170 days. A national story
is told once per campaign. A shared one can begin again after nine years at the earliest.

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
| Every closed system | The Man Who Told a Joke; The List |
| Poor countries | The Rains Fail; The Vaccination Teams; Power Cuts; Herders and Farmers; Money from Abroad; The Unlicensed Mines |
| Oil producers | The Oil Villages (poor); Jobs for the Young (middle income) |
| Richer monarchies | The Workers' Camps |
| Monarchies, further | The Family Allowances |
| Single-party states, further | The Village Land; The Model Factory |
| Mostly Muslim countries | The Pilgrim Season |
| Mostly Christian countries of middle income | The Parish School |
| Middle-income democracies | The Shipyard |
| Middle-income countries without a state press | Two Prices for a Doctor |
| Rich democracies | The Late Trains; The Waiting List |
| Small countries | The National Airline |
| Large poor countries | The City without a Plan |
| Kinds of place | The Eroding Coast; The Storm Season; Houses That Do Not Stand; The Dry Summer; The Fishing Grounds; The Narrow Passage; The Edge of the Desert; The Livestock Trade; The Neighbour's Port; Water from the Mountains; The Logging Concession; The Great Delta; The Hard Winter; The Far North; The Coffee Price; Cocoa and Cotton; The Garment Factories; The Coal Towns; The Discreet Banks; Disease on the Farms; The Mined Fields; After the Old Union; Objects from the Colonies; The Ancient Site; The High Plateau; Elephants and Villages; Life on the Gulf Coast; Pilgrims Abroad |
| Any government | A Morning in the Capital; The State of Your Health*; The Locked Archive; The Bridge That Needs a Name |
| The whole world | The Day the Tills Stood Still; The Tap and the Tanker; The Next Big Thing; People on the Road; The Summit on the Weather; The Price of Bread |

Stories marked * begin only when the government has a longer record of finished focuses and stories.
*The Price of Bread* waits for failed harvests. *The River Is Rising*, *The New Fever* and
*The Ground Moved* no longer begin: [floods, epidemics and earthquakes](shocks.md) now come from the
world itself. A campaign that is living through one finishes it.

## Measuring

`cargo run --release -p sim-core --example story_pace -- YEARS SEEDS CODE...` plays idle
campaigns that answer every card and prints how many cards came, how many were different and how the
world fared. Set `STORY_LIST=1` to list them.

One game with seed 2000 for each of five governments (United States, Russia, India, Saudi Arabia and
Cuba), before and after stories were added:

| Measured | 10 years before | 10 years now | 30 years before | 30 years now |
|---|---|---|---|---|
| Cards | 64 | 33–36 | 178 | 84–101 |
| Different cards | 24–27 | 33–36 | 25–28 | 69–75 |
| Closest repeat | 435–525 days | none | 405–480 days | 3135–4995 days |

These are single idle campaigns, not limits. Average approval, output, cash and debt stay close to
their earlier values. World tension runs a few points higher over the first ten years.

## Limits

- Consequences go through existing systems. A story does not create provinces, laws, people or
  organisations that the rest of the game knows about.
- Stories about a nuclear programme are left out here on purpose.
- Smaller states have no stories of their own.
