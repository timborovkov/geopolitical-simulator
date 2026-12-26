# Countries built from tables

A new campaign has 174 countries that can be played. Twenty-four are written by hand ([Playable countries](playable-countries.md)); the other 150 are built from tables when the pack is read. Each is a full nation: government, parties, laws, interest groups, economy, debt, currency, forces, provinces, relations, interests, agendas, a briefing and a national focus tree.

## What is sourced and what is estimated

`data/world-2000.json` holds one row a country. Every figure carries its year and a mark: published, or estimated by a rule written down in `scripts/build_world_table.py`. The list `missing` in the same file names all 342 estimated figures.

- **Politics:** head of government, parties, seats, election dates and system of rule on 1 January 2000 were read page by page; the pages are listed with each country. Left-right positions, internal tension and ideologies are judgements.
- **Economy:** World Bank, *World Development Indicators*, read on 24 December 2026. Taiwan: DGBAS, *National Accounts Yearbook 2024*; its 240,000 active ground troops from M. O'Hanlon, [Can China Conquer Taiwan?](https://www.brookings.edu/wp-content/uploads/2016/06/2000fall_IS.pdf) (Brookings, July 2000).
- **People:** number, ages, births, deaths and urban share come from `data/population-2000.json`, the peoples of each country and their shares from `data/peoples-2000.json` ([Population](population-design.md)). This table does not repeat them.
- **Buildings, goods and jobs:** the opening of the [economy](economy-design.md#sources-of-the-opening), which covers every country with the same rules as the 24 powers.
- **Electricity:** shares of generation by source, World Bank, 2000. Taiwan's are estimated by hand. Demand and the size of the grid follow from people and output, as for every power; there is no separate model of small or isolated grids, and nothing is bought from a neighbour's grid by name.
- **Towns:** Natural Earth, with a few places from GeoNames where a province had none; names as used in 2000.
- **States that were one in 2000:** Yugoslavia is Serbia, Montenegro and Kosovo added up (no output is published for Kosovo, so it is missing from the total); the people of Sudan include the south. The other series describe Serbia and northern Sudan alone.
- **Two corrections for play, both estimates:** poor countries enter with half of their published debt, because most of it was owed to public lenders far below market rates; the state's income is the published central tax share plus 6 to 11 points for local taxes, contributions and, in poor countries, grants.
- **Constitutions:** culture and state capacity are judged country by country in `data/constitutions-2000.json`. Thirty-one of these countries have every article written down. For the other 119 the death penalty, chambers, regions, official religion and terms come from [public lists](constitution-sources.md#plain-facts-of-the-other-119-countries); rights, court review, emergency rule, citizenship, secession and amendment follow from the system of rule and can differ from the real text. The system of rule itself is a judgement of how a country was governed: Sudan opens under the army, Algeria as semi-presidential, Yemen as presidential.
- **Monarchies:** nineteen parliaments under a monarch and eleven ruling monarchs open with their dynasty. Monarchs and named heirs: [CIA World Factbook 2000](https://www.gutenberg.org/ebooks/3672). Birth years: the Factbook, [Unofficial Royalty](https://www.unofficialroyalty.com/) and, for the Gulf, Nepal, Cambodia, Malaysia, Lesotho, Morocco and Tonga, encyclopedia entries on each person; accounts differ on the Emir of Kuwait (1926 or 1928; 1926 is used). Oman and Swaziland had named no heir. Cambodia elects its king and Malaysia's rulers take turns, which the game shows as a line of succession. Samoa's head of state held office for life but was not to be followed by an heir, so Samoa opens as a republic. Respect for the crown and strength of claims are authored.
- **Provinces:** 677, joined by hand from the first-level divisions of Natural Earth along real regions. Shares of population and output, peoples and restiveness of each province are **estimates from general reference knowledge**, marked as such in `data/world-provinces.json`. The outlines show present-day divisions. `scripts/world_peoples.py` writes the peoples of a province in the entries of the population table and brings them together with each people's national share.
- **Weak rows:** Belarus, Kyrgyzstan, Latvia and Tajikistan rest on fewer pages than the rest.
- **Authored for play:** forces, prestige, relations, moods, influence and every effect, as for the hand-made powers. Later politicians, officers and ambassadors have invented names from the country's language area.

### Simplifications

- Money is counted in whole millions and the economic rules need an economy of at least one billion dollars. Smaller ones are raised to that floor; the fact in the pack says so, and the menu, the dossier and the finance page mark output and debt as estimated.
- Somalia opens without a central government, under a collective leadership, in civil war. Afghanistan opens under the Taliban.
- Yugoslavia is one country with Montenegro and Kosovo as provinces of their own, Kosovo in three parts. Nothing keeps it together or breaks it up.
- Governments elected in 1999 that had not taken office yet do so on their day: Alfonso Portillo in Guatemala on 14 January 2000 and Jorge Batlle in Uruguay on 1 March 2000, with the new chambers. A change of government before that day cancels the date.
- Suspended or missing assemblies stay empty where the table says so (for example Ivory Coast, Haiti, Brunei).

## National focus tree

Twelve of these countries have a [tree of their own](focus-trees.md#the-36-plans): Spain, the Netherlands, Sweden, Greece, Yugoslavia, Mexico, Argentina, Indonesia, Vietnam, Ethiopia, DR Congo and Kazakhstan. The other 138 share one tree. The trunk and about 27 further focuses are the same; a chapter of five focuses, the opening burden and the motto follow the situation: war, oil, end of central planning, high income, island, landlocked, young and poor, middle income. The three goals of the country's own table are steps of the tree. A tree of its own replaces it country by country.

## Choosing one

The main menu has a field to find a country by name or code; a click on the map works too.

## A nation and its face

Such a country keeps its entry among the smaller states: influence, sphere, steadiness and development deals work on it as before. Its steadiness follows the real situation at home. A successful intervention brings down the real government. It cannot be invaded as a smaller state: that takes a declared war against its own forces.

- **Guarantees** are called when such a country is attacked, as an ally is; the guarantor may fail to come and pays for it. A government weighs who stands behind a country before it attacks.
- **Known interests:** a strong power that takes sides in an open dispute (the United States over Taiwan or Kuwait, Russia over Armenia) is expected to stand by its friend without any treaty, as long as relations are fair. No government starts a war of choice against that, nor lets a crisis run into one, and the war forecast names such powers.
- **Across the water** only the troops that ships can land count, and the landing suffers without command of the sea and the air. An ordinary navy lands few; carrier groups land many. China's fleet of 2000 cannot take Taiwan; one that was built up for years might.
- **Expeditions:** a government attacks a country it has no border with only over a quarrel of its own or a grave reason born in the campaign, not while rebels tie its army down at home, and reaches a landlocked country only through a neighbour that lets it pass.
- **Clients:** a war for a client also brings the country into the sphere of the winner. A client that is freed or breaks away leaves the sphere too.
- **Peace terms:** land changes hands province by province. The last province to go is the seat of government; with it the country becomes part of the winner, against its will. It keeps its people and its name, has no forces of its own, and can break away again.
- **By consent:** association brings a promise of defence, protection makes it a client, integration makes it a state inside the larger country with the right to leave. Every step is put to its own people, and nobody votes away the country of the player.
- **Lasting quarrels** such as those between Ethiopia and Eritrea or Armenia and Azerbaijan are now between governments that decide for themselves.

## Computer-run governments

Smaller nations decide every second or fourth month, in turns, unless they are at war, in revolt or have to answer a rescue offer. Quarrels arise between neighbours or states that already dislike each other. In the world council they vote in their regional group; one led by the player has a vote of its own.

## Earlier campaigns

`Content::grand_strategy_world` is the pack of new campaigns, `Content::grand_strategy_bundled` the one with the countries written by hand. A save finds its pack by hash and goes on with the countries it began with.

## Rebuilding the data

1. `python3 scripts/build_world_table.py` writes `data/world-2000.json`.
2. `python3 scripts/build_world_provinces.py --source-dir DIR` joins the divisions of `data/world-regions.json`.
3. `python3 scripts/build_province_borders.py` links the provinces.

## Not there yet

Focus trees of their own for the other 138, stories of their own, and independence of several provinces together.
