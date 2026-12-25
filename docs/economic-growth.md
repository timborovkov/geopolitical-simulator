# The whole economy

Gross domestic product is never set or grown by a rule. It is the value of everything a country
makes, less what is used up in making it. The code is in
`crates/sim-core/src/strategy/economy/`.

**State of the work.** The economy adds up from the bottom and every product has buyers. Private
investment does not add capacity to the five home sectors yet, and taxes, spending and rankings
still use the figure of 2000. See [what is missing](#what-is-missing).

## What is counted

- **Fourteen traded goods**, made and priced on the shared market of [industry](industry-and-research.md)
  and [home markets](economy.md).
- **Five sectors that sell at home**: farms for the home market, workshops and utilities,
  construction, private services, and public services.

*Volume* values everything at opening prices; its change is real growth. *Value* uses today's
prices, and exports earn the world price, so dear oil makes an oil seller richer without more
oil. Inflation is a [separate system](currencies-and-prices.md): prices here are relative to one another.

## Who buys

| Buyer | Orders come from | They change with |
|---|---|---|
| Households | Income after tax of four groups: workers, public staff, people on transfers, owners | Earnings, taxes, transfers, prices, number of people, mood |
| Companies | What production uses up | Output of the sector that uses it |
| Investors | Building, machines, fitting and planning | Size of the economy, confidence, building sites |
| Government | Public services, supplies, forces | The services level, earnings, unpaid bills, size of the forces |
| Buyers abroad | The world market | World prices, embargoes, freight |

Bread, heating and medicine follow income slowly; cars, electronics and software follow it more
than one for one. A family that earns less gives up the second group first. What becomes dear is
ordered less, and the total must fit the family's budget.

Things happen in this order: orders, then prices and hours within months. Families, companies and
ministries plan partly by what the country would earn with everyone at work. They use savings in a
slump and save in a boom, which keeps a bad month from feeding the next one without end.

## Two ways to count, one total

`econ_books` gives the same total by what was made and by who bought it: households, investment,
government, exports and imports of goods, and a line for stocks and trade costs. That last line is
what is left over: goods that went into or out of stock, and freight and losses in trade.

## Which layer owns what

| Flow | Owner |
|---|---|
| Quantities, prices, orders, value added | This economy with the goods market |
| Cash: wages paid, taxes collected, transfers, consumption spending, debt | The national accounts of the older rules |
| Income used to plan orders | Worked out here with the tax and transfer rules of the accounts. It is a plan and moves no money, so nothing is paid twice |
| Who lives and works in a country | `economy/people.rs`, the one place to connect a population by province |

## Sources

Opening shares are published estimates for 2000 from the World Bank's World Development
Indicators (CC BY 4.0), read on 24 December 2026:
[agriculture](https://data.worldbank.org/indicator/NV.AGR.TOTL.ZS),
[industry with construction](https://data.worldbank.org/indicator/NV.IND.TOTL.ZS),
[manufacturing](https://data.worldbank.org/indicator/NV.IND.MANF.ZS),
[services](https://data.worldbank.org/indicator/NV.SRV.TOTL.ZS),
[government consumption](https://data.worldbank.org/indicator/NE.CON.GOVT.ZS),
[fixed investment](https://data.worldbank.org/indicator/NE.GDI.FTOT.ZS), employment in
[agriculture](https://data.worldbank.org/indicator/SL.AGR.EMPL.ZS),
[industry](https://data.worldbank.org/indicator/SL.IND.EMPL.ZS) and
[services](https://data.worldbank.org/indicator/SL.SRV.EMPL.ZS),
[labour force](https://data.worldbank.org/indicator/SL.TLF.TOTL.IN) and
[unemployment](https://data.worldbank.org/indicator/SL.UEM.TOTL.ZS).

Exceptions:

- Russia's manufacturing share is that of 2002, the first published.
- The first three shares do not reach 100% because taxes on products are left out. The rest is
  spread in proportion.
- Myanmar's services are what agriculture and industry leave.

**Written by hand, because no figure is published there:** manufacturing in China and Myanmar;
government consumption and investment in Myanmar; every share of GDP for North Korea.

GDP itself is the figure each country already had; see [playable countries](playable-countries.md).

## How the opening is built

Each traded good counts with its value added. Construction is 28% of investment. Public services are
62% of government consumption, or less where the state buys many goods. Farms and workshops
fill what the published shares leave, and private services take the remainder, so the parts always
sum to the published GDP to the last million.

The goods market was sized for play before this page existed, so in some countries it holds more
industry than the published share and services are smaller by the same amount:

| Country | Industry here | Published | Services here | Published |
|---|---:|---:|---:|---:|
| Russia | 53.3% | 37.9% | 40.1% | 55.5% |
| Myanmar | 15.1% | 9.7% | 27.6% | 33.1% |
| Pakistan | 20.4% | 18.1% | 52.7% | 55.0% |

Every other country opens within a tenth of a percent of its published shares.

## Authored values

Every weight and response is written for play and is not a measurement: the shares above, how
strongly each product follows income and price, who buys what, the share of running costs paid to
other companies, the part of a slump that savings make up for, and the speed of prices and hours.

## What is missing

- No private investment pool, bankruptcies or new capacity in the five home sectors. Until then
  growth comes from industry and from hours, and a boom ends at the limit of capacity.
- Workers do not move between sectors, and output per worker outside industry stays that of 2000.
- Services are not traded across borders, so countries that sell them, such as the United Kingdom,
  have smaller exports here than published.
- Exchange rates do not yet pull large trade surpluses back.
- Taxes, public spending, debt ratios, upkeep and rankings still use the GDP of 2000.
