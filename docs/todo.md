# To-do list

The working list for the game: what is done, what is being built and what comes after, in order. The
formal requirements stay in the [implementation order](implementation-order.md) and the
[register](implementation-register.csv); this page is the short version in plain words. Tick an item
only when it is merged and works in the game.

## Principles

- An open world from 1 January 2000. Nothing later is scripted and nobody wins soon.
- Events and crises may be prepared, but the state of the campaign sets them off, and good policy can prevent them.
- Effects build over time.
- Every country is real and playable.
- The economy and the pops work as in Victoria 3, with our own code, words, numbers and art.
- Realistic, dark and modern; not flat and not like a mobile game.

## Done

- [x] 24 playable countries with provinces, parties, laws, relations and a national plan
- [x] Elections, parliaments, interest groups, laws, coups and revolutions
- [x] Alliances, treaties, crises, sanctions, embargoes, embassies and intelligence
- [x] Wars with fronts, peace deals, occupation; nuclear weapons and arms control
- [x] International organisations, the EU, unions and peaceful unification
- [x] Public debt, credit ratings, interest, wealth funds, currencies and inflation
- [x] Research tree, map modes, sound, tutorial, saves
- [x] Fewer wars between major powers, faster long games
- [x] Escape menu and switching country during a campaign
- [x] New look, icon and fonts

## Being built

1. [x] Correct start on 1 January 2000 and plain wording everywhere
2. [x] Bubbles in share and house prices that grow out of policy and can be avoided
3. [x] Energy and trade routes: pipelines, straits, blockades
4. [x] Population: pops by province, births, ageing, migration, borders, exit bans, pensions, forced labour laws
5. [ ] **Economy as in Victoria 3**
   - [ ] 50 to 60 goods instead of 14
   - [ ] Buildings in provinces with levels, production methods, inputs and outputs
   - [ ] Buildings hire from the pops, pay wages and dividends, grow and go bankrupt
   - [ ] Pops spend by wealth on their needs: real consumer demand
   - [ ] One market per country or customs union, and a world market through trade centres
   - [ ] Construction sector, private investment pool, state budget on the same money
   - [ ] Clear screens for buildings, market, construction, pops and budget; the old ones go
   - [ ] Long games with growth and recessions like those of real countries
6. [x] About 150 more countries as full countries, with a shared national plan at first
7. [x] Two or three named cities in each province that grow, can be renamed and show on the map
8. [x] Constitution: basic laws any country can change, monarchy and republic, big transformations, dominant parties that can lose, weak governments, countries without a parliament

## Next

9. [ ] Money: exchange rates between any two currencies, sums in the own currency, a fuller euro, new shared currencies
10. [ ] Statistics page: history, comparisons and rankings
11. [ ] Independence movements over several provinces (Serbia, Croatia, Quebec and others), carried by the people who live there
12. [ ] Single markets that move goods, workers and firms, open to any group of countries
13. [ ] Space programme: agencies, launch sites, satellites, Moon and Mars, partnerships, debris
14. [ ] Shocks: epidemics, droughts, earthquakes, bank runs, climate damage
15. [ ] Wars that are hard to end, and governments that work with wrong estimates
16. [ ] Own national plans for the further countries

## Before it is ready to play

- [ ] All systems above up to 8 merged and working together
- [ ] Tests pass and the game opens on Windows, macOS and Linux
- [ ] Thirty-year games run without a crash and stay lively
- [ ] Every main screen looked at and cleaned up
- [ ] A new player gets through the first hour without reading documents

## Known problems

- [x] Economies hardly grow over the years
- [ ] China and Nigeria grow at less than half their real pace, Vietnam at almost twice its own
- [ ] About a third of the provinces with a refinery open with one that loses money
- [ ] No whole campaign of thirty years has been played since the correction of the exchange rates
- [ ] Very small economies such as São Tomé jump from year to year
- [ ] Campaigns should differ more by causes: new deposits, bold or careful investors, industries that a government favours
- [ ] An Economy screen that shows how pops, buildings and the market hang together; the remaining finds on the economy screens
- [ ] An idle Ukraine runs out of money within about two years
- [x] Britain and Iran, and Britain and Myanmar, still go to war too often
- [x] The same events appear in many countries, and each important news card must be closed by hand
- [x] War forecasts show the exact strength of a foreign army
- [ ] Iran and Russia can still fall to nearly no legitimacy for a year or two, mostly when the player rules them and does nothing; fewer lost wars have made it rarer for a computer-run Iran
- [ ] The daily balance swings after the first month
- [x] Two campaigns with the same country share their automatic saves
- [x] Politics uses two different measures of support
- [x] Some long button labels are cut off; the guide's walkthrough overlaps the newer tour
- [ ] Generated surnames still repeat in long games: 18 are on file for each country
- [ ] Library updates waiting: interface and graphics libraries, two small ones
