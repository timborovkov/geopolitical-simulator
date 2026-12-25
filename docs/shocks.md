# Disasters, epidemics and climate

In the [grand-strategy campaign](grand-strategy.md) nature and disease strike countries that did not
ask for it. Nothing comes on a date and nothing repeats real history. Where a disaster can happen
follows from geography, climate and the season; whether it does is chance; how bad it gets depends on
wealth, on the state and on what governments did in the years before. Every rate, chance and effect
is an authored game value unless this page names a source.

## Where and when

`data/hazards.json` holds a world grid with cells of 2.5 degrees, built from public-domain
observations before 2000 ([sources](../data/README.md#natural-hazards-and-climate)): strong
earthquakes, tropical cyclones and their month, volcanoes, rain, how much rain differs from year to
year, the wettest month, and the warmest month. Each province reads the cell it lies in and the cells
around it, so a province added later has its risks from its position and coast alone.

| Hazard | Follows from | Season |
|---|---|---|
| Earthquake, tsunami | Strong earthquakes near by; a tsunami needs a very strong one and a coast | None |
| Storm | Cyclone tracks; winter storms on coasts of the middle latitudes | Cyclone month, or winter |
| Flood | Rain of the wettest month, a wet year | Months around the wettest |
| Drought | How uneven rain is; a dry spell lasts months and covers whole regions | Harvest year |
| Heatwave, wildfire | Warmth of the warmest month, dryness | Around the warmest month |
| Volcano | Volcanoes that erupted in historical times | None |

Sizes follow a steep curve: most events are small and stay in the list of regional news, one twice as
strong is about half as frequent, and a great one is rare. No event can hit more than a quarter of a
province's people and industry, so chance alone never ruins a country.

## What it does

An event has a *force*, the part of the province that is hit hard. Deaths depend on force, hazard,
income a head and protection. The rest builds up and heals slowly:

- people: the dead leave the [population](population-design.md) at the end of the month, by province and
  age. Homeless people return over months, sooner with relief. Each month one in fifty of those still
  without a home gives up and moves to a large, near and unharmed province of the same country. Lost homes also count
  among the reasons to go abroad, which is the only way out of a country with one province;
- cities: ruins that take months or years to clear; roads and power lines that must be rebuilt;
- output: part of the province's industry stands still until it is repaired;
- harvest: a drought lowers what the country's farms bring in. Stores, imports, money and grain from
  countries that answer an appeal fill the gap. Where they do not, people die of hunger, the youngest and the oldest first,
  and the drought's record carries its part of them;
- drought also leaves reservoirs low, so hydropower delivers less;
- the public purse pays for relief and repair; the government is judged by its answer.

One function per system in `shocks/harm.rs` does the damage, so that other systems can take over their part.

## Preparing

Six kinds of protection, each set to a level from none to high. The page shows for each what it prevents, and for
every level the price at once and a year. Money is due at once and every year;
the protection itself grows over years and decays slowly when it is cut.

| Protection | Helps against | Time to build |
|---|---|---|
| Building rules | Earthquakes, storms | 15 years |
| Warning systems | Storms, tsunamis, heat, volcanoes | 3 years |
| Dykes and drainage | Floods, storm surges, tsunamis | 8 years |
| Food stores and irrigation | Droughts; stores are used up and refilled | 4 years |
| Disaster service | All, and repair | 4 years |
| Epidemic control | Finds outbreaks early, traces contacts | 4 years |

A state that is corrupt or cannot reach its regions gets only part of what it pays for; this is the
state capacity of the constitution. Countries open with protection by income and
risk. Computer-run governments buy more after a disaster if they can afford it, and cut it when bills
stay unpaid.

## Answering

A large disaster brings a card: help with what is at hand, spend on full relief, ask other countries
for help, or play the damage down. Asking costs some prestige and brings money from governments that
think well of the country, and from rich ones. Playing it down is offered only where the press is not
free. It avoids the loss of trust at first, delays help and costs lives; if the truth comes out, trust
falls further. When another country is hit, the player can send help, which its government remembers.

## Epidemics

An outbreak starts by chance, more often where many people live in villages, incomes are low and the
climate is warm, or after a large disaster in a poor place. Its contagiousness, severity and way of spreading
come from the campaign seed. Each week it spreads inside provinces, through towns to other provinces,
and abroad along borders, travel and migration. Most die out in their region. A pandemic needs a
contagious disease that nobody caught in time.

Early discovery and contact tracing stop small outbreaks. Later there are advice, restrictions and
lockdowns, which slow the disease and cost income and patience. Reporting an outbreak openly alerts
others but costs some trade while it lasts; hiding it lets it spread unnoticed. Research produces
a vaccine after one to three years, sooner with modern medicine and when countries share results.
Organisations can take *Common health service* into their charter: members warn each other and share
vaccines. Diseases are nature's work only; there are no biological weapons in this system.

## Climate

Emissions follow the size of the economy, the demand for power and the way electricity is made. They warm the world by about two
tenths of a degree in ten years at the level of 2000. Warmth makes heat, drought, fire, floods and
strong storms more frequent, and earthquakes no different. Carbon policy
has levels from none to strict; it costs income and the goodwill of business and lowers emissions over
years. Organisations can adopt a *Climate treaty*, which binds members to at least the first level.
One country alone changes little.

Computer-run governments have no date for this. They weigh the harm that weather did at home in the last three
years, the warmth so far, income, people who march for clean air, the example of trading partners and close
allies, and the coal, oil and gas they live from; every step makes the next one harder. A government that
loses the will gives a step up. The same view decides who proposes and who accepts a climate treaty, and bad
weather makes a movement for clean air more likely. The player sees these reasons for the own country.

## On the screen

Provinces, **Disasters** shows what happened, the six kinds of protection, epidemics and rules, climate
policy, large disasters abroad and the risks of the own provinces. The map modes **Natural hazards**
and **Epidemics** colour every province. Large events at home bring a card; small ones stay in the
chronicle, and foreign ones reach the news only when thousands die or the damage is very large.

## How often

`crates/sim-core/src/strategy/shocks/tests.rs` plays thirty years with three seeds in the world of 174
countries and checks the result: 15 to 45 damaging earthquakes a year, 90 to 220 floods and 30 to 90
storms, most of them small, one to five disasters a year with over a thousand dead, and no country that
loses one in twenty of its people. Large disasters of two campaigns hardly ever share day, kind and place.
Protection changes the damage and never whether, when or where something strikes.

Six seeds of thirty years gave about 25 earthquakes, 160 floods and 50 storms a year, and three to four disasters a
year with over a thousand dead.

Epidemics alone, with governments that set rules, in 40 campaigns of thirty years: 51 killed over a million people
(one in about 24 years), 8 over ten million (one in about 150 years) and none over fifty million. The same diseases
without any rules killed 587 million people instead of 321 million. `epidemics_of_many_campaigns` prints the list, and
`governments_lower_the_deaths_of_a_pandemic` checks that rules save lives.

## Limits

- Earthquake risk rests on the catalogue of 1950 to 1999. Regions whose great earthquakes came earlier, such as Gansu
  and Shaanxi, count as quieter than their longer history shows.
- Hazards are averages of large cells; rivers, faults and slopes inside a province are not known.
- In campaigns begun before every country became a full nation, the smaller states have fixed protection by income and
  stability, and their hunger is estimated.

The code is in `crates/sim-core/src/strategy/shocks/`.
