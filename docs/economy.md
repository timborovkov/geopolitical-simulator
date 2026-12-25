# Home markets

How prices, jobs, companies and government tools work inside each playable country of the
grand-strategy campaign. The goods, the building queue and the world market are described in
[industry and research](industry-and-research.md); this layer sits on top of the same market
and adds no second one.

> **New campaigns** use buildings, 61 goods and markets by country, described in the
> [design of the economy](economy-design.md). The goods, levels and orders of industry on this page belong to the
> older layer, which older saves replay. In new campaigns it still runs in the background until it is replaced, but
> its screens are gone.

## The price at home

Every power has its own price for each of the fourteen goods. It starts from the world price
and adds what stands in between:

| Part | What moves it |
|---|---|
| Transport | Importers pay freight, exporters sell a little below the world price |
| Tariff | Paid on goods you have to import |
| Closed borders | Sanctions, war and blockades force goods onto longer roads |
| Licences | Few licences keep competitors out; a fast track helps them in |
| Season | Food is cheapest after the harvest, fuel in summer |
| Empty shelves | The first missing tenth costs a little, a missing third costs a lot |
| Unsold goods | A glut pulls the price down |
| Subsidy, sales tax, price cap | Your own rules |

The market page lists these parts under "Why this price", and their sum is always the price the
market is heading for. A price covers about a fourteenth of the gap each day.

Traders and factories hold **stocks**. They cover part of a gap for some weeks, then run thin.
After that the shortage travels: a factory without coal makes no steel, one without steel makes
no vehicles. The Supply chains page shows the links and marks the short ones.

## Who buys

Demand is the sum of six buyers: homes, factories, public services, builders, the armed forces
and traders refilling their stocks.

- **Homes** are ten social groups with their own purse. Food, heat and medicine are basic, clothes
  and household goods are comfort, cars, electronics and software are luxuries. When pay falls or prices
  rise, luxuries go first and bread last. Gloomy households put off a new car.
- **Fuels replace each other** when their prices drift apart.
- **Builders** follow your crews, private sites and investors' mood. **Forces** need much more in war.
- **Decades** change the mix: growing wealth adds much to software and medicine, little to bread
  and coal.

## Who makes

Output needs plants, workers, inputs, energy and, for raw materials, deposits that slowly tire.
Harvests differ from year to year.

- **Companies** hire when margins are good and send people home when they lose money. Plants that
  lose money for more than a year begin to close. State plants hold on longer and work a little less
  well.
- **Investors** build without your orders, out of saved profits. In a free market they are quick, in
  a mixed economy slower, and under a command economy planners choose instead, by shortage rather
  than profit.
- **Ownership** follows the economic law. A new law moves the state's share month by month, and the
  state's profit share goes to the Treasury.

## Work and pay

Industry employs unskilled, skilled and graduate workers. Pay rises when they are scarce, when
prices rise and when unions are free, and falls when many look for work. Lost industrial jobs
raise unemployment, which fades over about two years as people find other work. Low pay, or pay
eaten by inflation, brings **strikes**: they stop a third of one industry for some weeks unless you settle.

The figure for unemployment is the household economy's own count plus or minus what booms and
slumps in this layer have done.

## Good times and bad times

There is no scripted cycle. Investors compare profits with what they are used to and copy each
other. Optimism brings new sites and bigger purchases, so orders and prices rise. The new plants open
months later, supply overshoots, prices and margins fall, companies dismiss people and gloom spreads.
Cheap goods, idle hands and closed plants then prepare the recovery. Savings limit how much can be
built, and what counts as an ordinary profit adapts, so neither direction runs away.

## What a government can do

Every order shows its cost and the new home price before you confirm.

| Tool | Helps | Costs |
|---|---|---|
| Support for makers | Lower prices, better margins | The Treasury pays every month |
| Price cap | Cheaper at once | Importers stay away, goods slip abroad, shelves empty |
| Rationing | Halves the price jump, leaves goods to factories | People dislike queues; only during a shortage |
| Sales tax | Monthly income | Higher prices, less demand |
| Licences | Few: better margins for those inside. Fast track: more building | Few: dearer goods, no new private plants |
| National champion | More output, quicker building, private money follows | Influence and money; two at most |
| Nationalise | Its profits, slower dismissals | Compensation, worried investors, a little less output |
| Privatise | Cash now, better output | The state's profit share |
| Emergency contract | Forty days of supplies | Well above the market price; once in 90 days |
| Release reserves | A lower price at once | The reserve itself |
| Settle a strike | Work resumes | Money now, higher pay afterwards |

Tariffs, quotas, embargoes and reserves work as before and now show up in home prices. Other
governments use the same tools, one step a month at most.

## Two economies, one price

The older household economy keeps its own daily food and energy, because it counts physical units
for real households and its money is checked to the last coin. It has no steel or software, and
the goods market has no meals, so merging them would break one or the other. Instead the home
price of grain passes into the food bill and that of oil, gas and coal into the energy bill, about
half of each change, between 70% and 160% of the ordinary price. Dear grain therefore reaches family
budgets in both layers in the same direction.

## Where the money goes

Every payment is a transaction between real accounts.

- Subsidies, champions, compensation and strike settlements go from the Treasury to firms.
- Sales taxes, privatisation and the Treasury's share of industrial profits come from the external
  account, which stands for the goods market as a whole. Emergency contracts are paid to it.
- Builders on private sites are paid from the same account to households. The companies' savings
  that limit private building are a counter, not a cash account.

## For other systems

Read-only functions on `World`, for example for inflation or public finance:

| Function | Answer |
|---|---|
| `home_price_index`, `home_price_index_parts` | Price of the household basket (10 000 = ordinary) and each good's share |
| `home_price_change` | Change of that index over some months, in hundredths of a percent |
| `home_wage_index`, `home_wage_growth` | Pay beyond productivity, and its change |
| `home_demand_pressure` | Demand against what the country could make and buy, 1000 = balanced |
| `home_trade_value` | Exports and imports by value |
| `home_dependence` | Share of energy and food that comes from abroad |
| `home_supplier_loss` | Supply and price if one supplier stopped selling |
| `home_jobless`, `home_flows`, `home_price_parts`, `home_warnings` | Unemployment, buyers and sources, price parts, advice |

## What sample worlds look like

Four idle ten-year worlds, before and after this layer, with the same players and seeds. These are
observations, not guarantees.

| At year 10 | Before | After |
|---|---|---|
| Trade, share of GDP | 4.6 to 7.9% | 4.2 to 8.7% |
| Industrial profit, share of GDP | 10.5 to 11.9% | 8.2 to 14.0% |
| Country and good pairs running short | 2.4 to 4.3% | 0 to 1.9% |
| Worst supply | 66 to 71% of needs | 78 to 96% |
| Cash of other governments, share of GDP | 13 to 21% | 13 to 21% |
| Approval | 54 to 76% | 52 to 76% |
| Wars ended or under way | 0 to 2 | 0 to 3 |

World prices stayed between 70 and 126 (before: 72 and 127). After thirty years, two worlds had
trade of 7.3 and 7.9%, profit of 23.6 and 24.6% (before: 19.8 and 19.3%), cash of 13 to 21%,
approval of 43 to 76%, and 7 and 17 wars (before: 9 and 14). In ten years a country's investors swung between gloom and optimism four or five
times on average. Industrial output shrank year on year in about 4% of months and grew by up to about
15% in the best. Booms and slumps often come together across countries, because all share one world
price.

`cargo run --release -p sim-core --example economy_report -- GBR 2000 10` prints these figures.

## What was written by hand

Income and price responses, skill mixes, buyer shares, social groups' shares of the bill, seasons,
harvest luck, depletion, ownership shares and every threshold are authored game values. They are
shaped to behave like an economy and are not statistics.

## What is not modelled

- Companies have no names, branches or balance sheets of their own.
- A shortage is national: goods do not travel between [provinces](provinces.md).
- Smaller states trade at the world price and have no home market.
- The published GDP figure belongs to the older accounts. Booms move industrial output, pay, prices
  and jobs, but hardly GDP.
- Inflation, interest, exchange rates and debt belong to [public finance](public-finance.md) and
  [currencies and prices](currencies-and-prices.md). The home price index only measures prices
  relative to an ordinary year.
