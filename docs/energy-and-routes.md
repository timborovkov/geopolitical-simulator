# Energy and trade routes

Ships, pipelines and power stations carry the economy. This page says what they do in the game, which
parts are fact and which are game values. The code is in `crates/sim-core/src/strategy/routes/`.

## Sea routes

Ten narrow places decide how goods travel: the Strait of Hormuz, the Suez Canal, Bab el-Mandeb, the
Strait of Malacca, the Turkish Straits, the Danish Straits, the Strait of Gibraltar, the Panama Canal, the
Taiwan Strait and the Cape of Good Hope. Every country ships through its own waters to every other, by the
quickest way. From that and from who sells and buys what, the game works out how much of a country's oil,
gas, bulk goods and other goods passes each place. The result is refreshed once a week.

Danger runs from 0 to 100. From 15 a passage is **threatened**, from 60 it is **closed**.

| Cause | Danger |
|---|---|
| War on its shores | Grows with the war |
| Stop and search | +26 |
| Closed by the government on the shore | +82 |
| Mines | up to +70, and +26 more while the minefield is guarded. They stay until swept |
| Pirates, storms, a ship aground | Small or short |

- Danger builds up in about three weeks and fades over months. Ships that cannot pass take the way round
  if there is one: freight rises, and part of the cargo is late. The Gulf and the Black Sea have no way
  round by sea; only pipelines avoid them.
- Only governments on the shore can obstruct a passage: a power that lies there, the power that holds the
  shore, or one that controls the small state there. In peace this brings infamy, anger, lost trust
  and a reason for war to everyone who depends on it. Foreign ships then avoid its own ports too. A passage with a treaty of its own costs more.
- A government can also refuse the ships of one country.
- **Escorts** cut the danger for your own ships by 45%, in a canal by 15%. **Minesweepers** clear mines.
  Both cost money every month. You can **pay for a year of passage** if the closer agrees.
- In a crisis you can demand that a passage or a valve is opened.

## Pipelines

Twenty-one lines carry oil and gas or are being built on the first day; fifteen more are plans a government can
propose. Every power on the way must agree, and so must the smaller states; the hardest to convince is
named. A line takes years.

- **Supplier and transit countries** control a valve: open, half or shut. Shutting it brings
  infamy unless the customer is an enemy in war, costs opinion and trust, and costs the seller its sales.
- Customers find other sellers over about two years, up to 65% of what is missing.
- Transit countries earn fees. Neighbours on cold terms may quarrel over them; the line then runs half
  empty until it is settled.
- War, rebellion and weak states along the way can lead to sabotage. Repairs take months.
- Whoever could cut your fuel weighs more in a crisis with you.
- A line to a port beyond a passage keeps oil flowing when the passage is shut.

## Power supply

Each power has a mix of coal, oil, gas, nuclear, hydro and renewable power. Demand grows with the economy
and with new factories. Private utilities follow about two thirds of it; the rest is up to the government.

- **Stations** take three to nine years, stand in a province and need money up front. At most two are built at once.
  Coal and nuclear stations cost some mood in their province. Hydro needs rivers, nuclear needs a civil
  nuclear industry, renewables need research into wind farms.
- **Fuel** comes from the market. If too little coal, oil or gas reaches the country, the stations slow
  down. Dry years do the same to dams.
- **Too little power** means cuts that spread over a season. They slow industry and lower the public mood.
  You choose who goes short first: everybody, industry or homes. Countries that lived with cuts in 2000 are
  used to them and only suffer from more.
- **Reserves** of oil, gas and coal are set in days of need. They open by themselves when supplies run
  short, and you can release a month at a time.

## Where to see it

- **Trade routes** map mode: sea lanes as wide as their traffic, passages with their state, pipelines with
  their flow, and who depends on what. Hover for reasons and numbers, click a passage to open it.
- **Energy** in the Industry panel: power supply, fuel from abroad, sea routes and pipelines.
- Alerts when a passage or pipeline you depend on is in trouble, and when power runs short.

## Other governments

They build stations for the demand of five years ahead, protect ships on routes they need, sweep mines, pay for
passage and settle quarrels. They shut a passage or a valve almost only in war, and open it again when
the war ends.

In an unattended run of twelve years nobody closed a passage, valves were shut or halved for 13 of the more
than 3,000 months of all lines together, governments began 117 power stations, and six new pipelines were
started, among them Blue Stream and the Baltic line. The worst power cut above the usual was 20% of demand, in
Iran during a war in which it lost provinces with their stations; it ended within months of the peace.
In a trial, sixty days after Iran closed the Strait of Hormuz 78% of Japan's oil still arrived and the oil price
stood 18% higher. These are observations, not guarantees.

## Facts and their sources

Read in December 2026. Encyclopaedia articles are named as such.

**Rules of passage**

- Turkish Straits: [Montreux Convention, 1936](https://cil.nus.edu.sg/wp-content/uploads/2019/02/1936-Convention-Regarding-the-Regime-of-the-Straits.pdf).
  Articles 2 to 4 give merchant ships of every flag complete freedom in peace. Under article 5 Turkey, when at war,
  may refuse ships of its enemies.
- Suez Canal: [Constantinople Convention, 1888](https://en.wikisource.org/wiki/Convention_of_Constantinople),
  article 1: "always be free and open, in time of war as in time of peace".
- Panama Canal: [Neutrality Treaty, 1977](https://pancanal.com/wp-content/uploads/2021/09/NeutralityTreaty.pdf), article 2: open to all
  nations in peace and in war. Panama took over the canal on 31 December 1999.
- Danish Straits: [Copenhagen Convention, 1857](https://en.wikipedia.org/wiki/Copenhagen_Convention_of_1857) (encyclopaedia): no more tolls.
- Other straits: [Law of the Sea Convention, part III](https://www.un.org/Depts/los/convention_agreements/texts/unclos/part3.htm),
  articles 38 and 44: ships in transit may not be hampered or suspended. Iran signed and did not ratify it.

**Ways round.** The [United States energy agency](https://www.eia.gov/international/analysis/special-topics/World_Oil_Transit_Chokepoints)
gives about 15 more days between the Arabian Sea and Europe round the Cape, the Sunda and Lombok straits instead of
Malacca, and the pipelines across Saudi Arabia and Abu Dhabi instead of Hormuz. Its page has today's flows. No
flow figures for 2000 were found, so the game's own opening shares are worked out, not quoted.

**Piracy.** The [International Maritime Bureau](https://iccwbo.org/) counted 469 attacks in 2000, 75 of them in the Malacca Straits.
That is why Malacca opens with more danger than the others.

**Pipelines on 1 January 2000** (encyclopaedia articles unless noted)

| Line | Fact used |
|---|---|
| [Druzhba](https://en.wikipedia.org/wiki/Druzhba_pipeline) | 1.2 to 1.4 million barrels a day, two branches |
| [Yamal–Europe](https://en.wikipedia.org/wiki/Yamal%E2%80%93Europe_pipeline) | Belarus and Poland sections ready in September 1999; 33 bn m³ when complete |
| Brotherhood and Soyuz | Over nine tenths of Russian gas for Europe crossed Ukraine in the 1990s, 141 bn m³ of transit in 1998 (Oxford Institute for Energy Studies) |
| [Trans-Balkan](https://en.wikipedia.org/wiki/Trans-Balkan_pipeline) | 17 to 25 bn m³ a year |
| [Kirkuk–Ceyhan](https://en.wikipedia.org/wiki/Kirkuk%E2%80%93Ceyhan_Oil_Pipeline) | 1.6 million barrels a day in two pipes |
| [East–West line, Saudi Arabia](https://en.wikipedia.org/wiki/East%E2%80%93West_Crude_Oil_Pipeline) | In use since 1981, about 5 million barrels a day |
| [Sumed](https://en.wikipedia.org/wiki/Sumed_pipeline) | 2.5 million barrels a day |
| [Trans-Mediterranean](https://en.wikipedia.org/wiki/Trans-Mediterranean_Pipeline) | Since 1983, about 30 bn m³ |
| [Maghreb–Europe](https://en.wikipedia.org/wiki/Maghreb%E2%80%93Europe_Gas_Pipeline) | Since 1996, first 8.6 bn m³ |
| [Interconnector](https://en.wikipedia.org/wiki/Interconnector_(North_Sea)) | Since 1998, 20 bn m³ from Britain |
| [Bolivia–Brazil](https://en.wikipedia.org/wiki/GASBOL) | First stage June 1999, 11 bn m³; the south opened in March 2000 and counts as open here |
| [Baku–Supsa](https://en.wikipedia.org/wiki/Baku%E2%80%93Supsa_Pipeline) | Since 1999, about 145,000 barrels a day |
| [Yadana](https://en.wikipedia.org/wiki/Yadana_gas_field) | Since 1998, Myanmar to Thailand |
| Canada to the United States | 94% of American gas imports in 2000, 3.5 trillion cubic feet ([Department of Energy](https://fossil.energy.gov/programs/gasregulation/analyses/Focus/4th00foc.pdf)) |
| [Caspian Pipeline](https://en.wikipedia.org/wiki/Caspian_Pipeline_Consortium) | Under construction, in use from 2001 |
| [Tabriz–Ankara](https://en.wikipedia.org/wiki/Tabriz%E2%80%93Ankara_pipeline) | Agreed in 1996, in use from 2001, 14 bn m³ |

The Norwegian, Dutch, Finnish and Canadian oil lines existed, but no source was read for their capacity, so
the game gives none.

**Plans.** Agreed or discussed by 2000:
[Blue Stream](https://en.wikipedia.org/wiki/Blue_Stream) (contract of 1997),
[Baku–Tbilisi–Ceyhan](https://en.wikipedia.org/wiki/Baku%E2%80%93Tbilisi%E2%80%93Ceyhan_pipeline) (agreement of 18 November 1999),
[the Baltic line](https://en.wikipedia.org/wiki/Nord_Stream_1) (1997),
[Kazakhstan–China](https://en.wikipedia.org/wiki/Kazakhstan%E2%80%93China_oil_pipeline) (1997),
[Turkmenistan–India](https://en.wikipedia.org/wiki/Turkmenistan%E2%80%93Afghanistan%E2%80%93Pakistan%E2%80%93India_Pipeline) (1995),
[Iran–Pakistan–India](https://en.wikipedia.org/wiki/Iran%E2%80%93Pakistan_gas_pipeline) (1995),
[East Siberia to China](https://en.wikipedia.org/wiki/Eastern_Siberia%E2%80%93Pacific_Ocean_oil_pipeline) (energy agreement of 1996).
Built or planned later, and in the game as possibilities:
[Algeria–Spain](https://en.wikipedia.org/wiki/Medgaz),
[Norway–Britain](https://en.wikipedia.org/wiki/Langeled_pipeline),
[the Arab gas line](https://en.wikipedia.org/wiki/Arab_Gas_Pipeline),
[Habshan–Fujairah](https://en.wikipedia.org/wiki/Habshan%E2%80%93Fujairah_oil_pipeline),
[South Caucasus](https://en.wikipedia.org/wiki/South_Caucasus_Pipeline),
[Central Asia–China](https://en.wikipedia.org/wiki/Central_Asia%E2%80%93China_gas_pipeline) and
[Siberia–China](https://en.wikipedia.org/wiki/Power_of_Siberia). The Siberia–Korea line is a game idea.

**Electricity mix.** Shares of production in 2000 by source from the World Bank's public interface, for
example [coal](https://api.worldbank.org/v2/country/DEU/indicator/EG.ELC.COAL.ZS?date=2000); the others are
`EG.ELC.PETR.ZS`, `EG.ELC.NGAS.ZS`, `EG.ELC.NUCL.ZS`, `EG.ELC.HYRO.ZS` and `EG.ELC.RNWX.ZS`. They are rounded to a
tenth of a percent. Thirty countries have their own row. Any other gets the world average.

**Reserves.** Members of the International Energy Agency must hold
[90 days of net oil imports](https://www.energy.gov/ceser/spr-quick-facts). The game offers the choice and does not
enforce the rule.

**Everything else is a game value**: which waters a country ships through and in which proportion, days at sea, the
share of imports each pipeline carries, costs, fees, building times, danger, infamy, spare
capacity in 2000 and every effect. They follow the order of size of published figures and are not
statistics.

## Limits

- Ships are not single units. Navies matter through war, blockades and escorts.
- Electricity does not cross borders, and one figure stands for a country's grid.
- Smaller states have no power supply of their own. Their exports suffer from closed passages, their imports do not.
- Oil fields do not run dry.
- Sea lanes and pipelines are drawn as courses, not as charts.
