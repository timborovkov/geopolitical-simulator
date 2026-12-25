# Countries built from tables

A new campaign has 168 countries that can be played. Eighteen are written by hand ([Playable countries](playable-countries.md)); the other 150 are built from tables when the pack is read. Each is a full nation: government, parties, laws, interest groups, economy, debt, currency, forces, provinces, relations, interests, agendas, a briefing and a national focus tree.

## What is sourced and what is estimated

`data/world-2000.json` holds one row a country. Every figure carries its year and a mark: published, or estimated by a rule written down in `scripts/build_world_table.py`. The list `missing` in the same file names all 347 estimated figures.

- **Politics:** head of government, parties, seats, election dates and system of rule on 1 January 2000 were read page by page; the pages are listed with each country. Left-right positions, internal tension and ideologies are judgements.
- **Economy and people:** World Bank, *World Development Indicators*, read on 24 December 2026. Taiwan: DGBAS, *National Accounts Yearbook 2024*.
- **States that were one in 2000:** Yugoslavia is Serbia, Montenegro and Kosovo added up (no output is published for Kosovo, so it is missing from the total); the people of Sudan include the south. The other series describe Serbia and northern Sudan alone.
- **Two corrections for play, both estimates:** poor countries enter with half of their published debt, because most of it was owed to public lenders far below market rates; the state's income is the published central tax share plus 6 to 11 points for local taxes, contributions and, in poor countries, grants.
- **Provinces:** 677, joined by hand from the first-level divisions of Natural Earth along real regions. Shares of population and output, main peoples and restiveness of each province are **estimates from general reference knowledge**, marked as such in `data/world-provinces.json`. The outlines show present-day divisions.
- **Weak rows:** Belarus, Kyrgyzstan, Latvia and Tajikistan rest on fewer pages than the rest.
- **Authored for play:** forces, prestige, relations, moods, industry levels, influence and every effect, as for the hand-made powers. Later politicians, officers and ambassadors have invented names from the country's language area.

### Simplifications

- Money is counted in whole millions and the economic rules need an economy of at least one billion dollars. Smaller ones are raised to that floor; the fact in the pack says so.
- Somalia opens without a central government, under a collective leadership, in civil war. Afghanistan opens under the Taliban.
- Yugoslavia is one country with Montenegro and Kosovo as provinces of their own, Kosovo in three parts. Nothing keeps it together or breaks it up.
- Governments elected in 1999 that had not taken office yet do so on their day: Alfonso Portillo in Guatemala on 14 January 2000 and Jorge Batlle in Uruguay on 1 March 2000, with the new chambers. A change of government before that day cancels the date.
- Suspended or missing assemblies stay empty where the table says so (for example Ivory Coast, Haiti, Brunei).

## National focus tree

These countries share one tree. The trunk and about 27 further focuses are the same; a chapter of five focuses, the opening burden and the motto follow the situation: war, oil, end of central planning, high income, island, landlocked, young and poor, middle income. The three goals of the country's own table are steps of the tree. Trees of their own can replace this one country by country.

## Choosing one

The main menu has a field to find a country by name or code; a click on the map works too.

## A nation and its face

Such a country keeps its entry among the smaller states: influence, sphere, steadiness and development deals work on it as before. Its steadiness follows the real situation at home. A successful intervention brings down the real government. It cannot be invaded as a smaller state or taken in by association: that takes a declared war, or a federation.

## Computer-run governments

Smaller nations decide every second or fourth month, in turns, unless they are at war, in revolt or have to answer a rescue offer. Quarrels arise between neighbours or states that already dislike each other. In the world council they vote in their regional group; one led by the player has a vote of its own.

## Earlier campaigns

`Content::grand_strategy_world` is the pack of new campaigns, `Content::grand_strategy_bundled` the one with the countries written by hand. A save finds its pack by hash and goes on with the countries it began with.

## Rebuilding the data

1. `python3 scripts/build_world_table.py` writes `data/world-2000.json`.
2. `python3 scripts/build_world_provinces.py --source-dir DIR` joins the divisions of `data/world-regions.json`.
3. `python3 scripts/build_province_borders.py` links the provinces.

## Not there yet

Focus trees and stories of their own, movement of people between provinces, independence of several provinces together, and the war and peace rules listed as open for countries with two entries.
