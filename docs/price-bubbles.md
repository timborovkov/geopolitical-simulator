# Share and house price bubbles

In the [grand-strategy campaign](grand-strategy.md) share prices and house prices can rise faster
than the economy behind them. A crash is never scheduled. It comes only where prices have been
allowed to overheat, and a government can prevent it. Every number on this page is an authored game
value, not a historical statistic.

## What moves prices

Each country has two readings from 0 to 100, one for shares and one for homes. They change once a
month. The central bank page lists every cause with its number:

| Cause | Effect |
|---|---|
| Central bank rate, allowing for expected inflation | A low rate heats prices, a high rate cools them |
| World credit | Easy credit heats prices, tight credit cools them |
| Growth over the last year | Electronics and services move shares, all industry moves homes |
| Technology boom, building boom | Heat shares and homes respectively |
| Supervision of banks | Light supervision heats prices, strict supervision cools them |
| Economic system and land law | A free market heats prices; guided and command economies cool them, as do public housing and state land for homes |
| Levy on share and property deals | Cools both |
| High prices themselves, memory of a crash | Slow a further rise |

At the start share prices are already high in the United States and raised in the United Kingdom,
Germany, France, South Korea, Finland and Canada. These opening values are estimates for play.

## Warning, choice, crash

- From 45 the central bank warns, names the two main causes, and a decision card asks what to do. For
  shares it is the "Speculative Overheating" chapter of Global Technology Boom; for homes it is
  House Prices and Bank Lending. Each answer states what it does to prices.
- Below 60 there is no risk. From 60 the page shows the chance of a crash each month. It grows
  with the reading and is higher when the bank raises rates sharply. Chance decides the month;
  no year or date is involved.
- A crash lowers income for two years, costs approval and upsets business. A fall in house prices also
  damages banks and is much the more serious of the two. Trading partners lose income in proportion to
  the size of the country, trade agreements and a shared currency, and those with overheated prices of
  their own may fall with it.
- A banking crash with frozen credit across the world needs such a crash in a large economy. The
  world credit cycle alone now turns tight at worst, unless a large bubble is waiting.

## What a government can do

The central bank page has an order for the rules of banks and markets: light, ordinary or strict
supervision, with or without a levy. Strict rules cost a little income and the goodwill of business,
and reduce the damage of a crash. The rules then stand for half a year. The central bank rate works
as well, at its usual price. Other governments get the same warnings and use the same order; able
administrations react sooner.

Focuses that once waited for 2008, such as Ring-Fence the Banks and Financial Regulation, now need a
warning or a crash in the country itself.

## Limits

- One reading per country and kind; no single companies, cities or banks.
- House prices do not change the housing figures of provinces.

The code is in `crates/sim-core/src/strategy/stories/bubble_run.rs` and `bubbles.rs`.
