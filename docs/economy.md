# The economy in play

How work, goods, prices and building hang together in the grand-strategy campaign, and what a government can do.
Formulas, sources and known faults are in the [design of the economy](economy-design.md); research and trade
policy are in [industry and research](industry-and-research.md).

## The loop

- **People work in buildings.** Farms, mines, factories, shops, offices, schools and barracks stand in
  [provinces](provinces.md) and hire people by profession.
- **Buildings buy and sell.** Each turns some of the 61 goods into others and needs its inputs to do so.
- **Prices follow orders.** Every country or customs union has one price for each good. More buyers than sellers
  raise it, and more sellers lower it. Shops, housing, health care, schooling and other local goods have a price in each province.
- **Profit pays people.** It pays wages first, then owners, and part of it goes into new buildings.
- **People spend.** Food and heat come first, cars and travel last. Their orders are most of the demand.
- **What earns well grows.** What loses money for long cuts pay, dismisses people and closes.

There is no scripted cycle. Every dollar that somebody pays somebody else receives.

## What a government can do

| Order | Helps | Costs |
|---|---|---|
| Order a building | More of a good that is scarce; the state owns it | Points from the state's building budget; 13 weeks at least |
| Set the building budget | Faster building | The Treasury pays every week |
| Fix a method | More output or fewer hands | Other inputs, sometimes jobs |
| Subsidise a kind of building | No dismissals while it loses money | The Treasury pays the losses |
| Nationalise or sell a business | Its profits, or cash at once | Its price, or its profits. The economic law sets limits |
| Duties by good | Income, shelter for makers | Dearer goods, annoyed sellers |
| Reserves | Goods for a bad year | Bought at the market price |

Taxes, public services and benefits are part of the same loop: see [public finance](public-finance.md).

A state that owes more than four weeks of its revenue no longer pays in full. Wages of public staff, benefits, free
care and schooling, and orders for its offices shrink by 4% for each further week, to a quarter at the least, until it
spends what comes in. Taxes, a loan or lower spending bring full pay back. These figures are authored.

## Strikes

Pay that falls behind prices brings strikes: one industry makes seven tenths less for four to nine weeks. Free unions strike more
often than official ones, and banned ones seldom. A [wage pact](currencies-and-prices.md) prevents strikes and
ends one that is under way.

## Fourteen groups of goods

Tariffs, sanctions, treaties, stories and research speak of fourteen groups, such as metals or medicines. Each of the
61 goods belongs to one of them. The figures by group (output, needs, trade, prices, factories) are sums over
the buildings and markets, counted after every week. They steer nothing by themselves.

A **supply contract** delivers its part even when straits, pipelines or an export quota keep the rest away. A ban on
exports stops it too.

## Food and energy bills

The household figures of older systems still count their own food and energy. The price of grain passes into
that food bill and the price of oil, gas and coal into the energy bill, about half of each change, between 70% and
160% of the ordinary price.

## For other systems

Read-only functions on `World`:

| Function | Answer |
|---|---|
| `home_price` | Price of a group at home, 10 000 = ordinary |
| `home_price_index_parts`, `home_price_trend` | What each group adds to the household basket, and changes over some months |
| `home_wage_growth` | Change of pay beyond productivity |
| `home_demand_pressure` | Demand against what the country makes and buys, 1000 = balanced |
| `home_trade_value`, `home_dependence` | Exports and imports by value; share of energy and food from abroad |

The buildings, markets and accounts themselves are in `EcoState`.

`cargo run --release -p sim-core --example economy_report -- GBR 2000 10` prints output by country, trade and
prices of an unattended campaign, one line a year.

## What was written by hand

The odds and length of strikes, the harvest, the size of reserves and every threshold named here are authored game values.
The opening of 2000 uses published figures, listed with their gaps in the [design](economy-design.md#sources-of-the-opening).
