# Economy: design

**Reviewed 25 December 2026, being built.** See [progress](#progress). The economy is to follow Victoria 3 as closely as
we can: the same parts, joined in the same loop. Code, names, texts and numbers are our own, and the
setting is the year 2000. How it plays is described in [the economy in play](economy.md).

**Evidence.** The mechanics were checked on 25 December 2026 against search extracts of the developer
diaries on [markets](https://forum.paradoxplaza.com/forum/threads/victoria-3-dev-diary-9-national-markets.1484917/),
[employment](https://forum.paradoxplaza.com/forum/developer-diary/victoria-3-dev-diary-11-employment-and-qualifications.1487723/),
[standard of living](https://forum.paradoxplaza.com/forum/threads/victoria-3-dev-diary-13-standard-of-living.1489327/),
[construction](https://forum.paradoxplaza.com/forum/threads/dev-diary-36-construction.1513612/),
[ownership](https://admin-forum.paradoxplaza.com/forum/developer-diary/victoria-3-dev-diary-110-building-ownership-foreign-investment.1647879/) and
[the world market](https://admin-forum.paradoxplaza.com/forum/developer-diary/victoria-3-dev-diary-143-trade-rework-the-world-market.1733205),
and against a summary of the official page on [customs unions](https://www.paradoxinteractive.com/games/victoria-3/news/dev-diary-37-market-expansion).
The wiki and the forum pages themselves could not be opened. Rules marked † rest on general knowledge of
the game, not on a page that was read. Every number here is authored for play unless a source stands beside it.

## The loop

People work in buildings. Buildings buy goods and sell goods in a market. Prices follow buy and sell orders.
Profit pays wages and dividends. People spend on needs, and their orders are the demand. Buildings that earn
well hire, and grow from the investment pool or by order of the government.

## Units

- **A level** is 5,000 posts.† Levels are stored in hundredths, so small countries can have small buildings.
- **A quantity** is stored as its value at base prices, in dollars a week. One number serves
  orders, output and real GDP. The good's unit and base price turn it into tonnes or barrels for the player.
- **A price** is stored in ten-thousandths of the base price.
- **Money** is stored in whole dollars of 2000 (`i64`).

## Goods

<!-- table:goods -->

| Good | Group | Unit | Base price, $ | Crosses borders | Made by | Bought by |
|---|---|---|---:|---|---|---|
| Grain | staple | tonne | 130 | yes | Grain farms, Smallholdings and informal work | Homes, Livestock farms, Fishing ports, Food factories and 1 more |
| Meat and dairy | staple | tonne | 1,500 | yes | Livestock farms, Smallholdings and informal work | Homes, Food factories, Shops and restaurants |
| Fish | staple | tonne | 1,300 | yes | Fishing ports | Homes, Food factories |
| Fruit and vegetables | staple | tonne | 400 | yes | Grain farms, Fruit and vegetable farms, Smallholdings and informal work | Homes, Food factories, Drinks and tobacco works |
| Groceries | staple | tonne | 1,100 | yes | Food factories | Homes, Shops and restaurants, Hospitals, Army bases and 2 more |
| Timber | staple | cubic metre | 70 | yes | Forestry, Smallholdings and informal work | Homes, Fishing ports, Coal mines, Iron ore mines and 11 more |
| Clothes | staple | thousand garments | 5,000 | yes | Clothing factories | Homes, Fashion houses, Army bases |
| Furniture | staple | thousand pieces | 60,000 | yes | Furniture works | Homes |
| Household goods | staple | tonne | 2,500 | yes | Household goods works | Homes |
| Sugar | industrial | tonne | 200 | yes | Sugar estates | Food factories, Drinks and tobacco works |
| Coffee and tea | luxury | tonne | 1,700 | yes | Coffee and tea estates | Homes |
| Drinks | luxury | thousand litres | 1,200 | yes | Drinks and tobacco works | Homes, Shops and restaurants |
| Tobacco | luxury | million cigarettes | 30,000 | yes | Tobacco estates, Drinks and tobacco works | Homes, Drinks and tobacco works |
| Designer clothes | luxury | thousand garments | 60,000 | yes | Clothing factories, Fashion houses | Homes |
| Luxury goods | luxury | thousand dollars | 1,000 | yes | Jewellers and luxury makers | Homes |
| Household appliances | luxury | thousand machines | 180,000 | yes | Appliance works | Homes |
| Consumer electronics | luxury | thousand devices | 150,000 | yes | Electronics works | Homes, Software and media houses, Telephone networks, Army bases and 2 more |
| Cars | luxury | vehicle | 14,000 | yes | Car works | Homes, Construction sector, Railways and haulage |
| Computers | luxury | thousand machines | 1,100,000 | yes | Electronics works, Computer works | Homes, Software and media houses, Construction sector, Shops and restaurants and 7 more |
| Medicines | luxury | thousand treatments | 25,000 | yes | Medicine works | Homes, Livestock farms, Hospitals |
| Software and media | luxury | thousand dollars | 1,000 | yes | Software and media houses | Homes, Machine works, Semiconductor works, Fashion houses and 9 more |
| Coal | industrial | tonne | 30 | yes | Coal mines | Homes, Coal power stations, Steelworks, Chemical works and 3 more |
| Crude oil | industrial | barrel | 28 | yes | Oil fields | Refineries, Chemical works |
| Natural gas | industrial | thousand cubic metres | 110 | yes | Oil fields, Gas fields | Homes, Gas power stations, Steelworks, Aluminium works and 8 more |
| Uranium | industrial | tonne | 25,000 | yes | Uranium mines | Nuclear power stations |
| Iron ore | industrial | tonne | 25 | yes | Iron ore mines | Steelworks |
| Copper | industrial | tonne | 1,800 | yes | Copper mines | Electrical works, Appliance works, Arms works, Ammunition works and 1 more |
| Bauxite | industrial | tonne | 25 | yes | Bauxite mines | Aluminium works |
| Other metals | industrial | tonne | 4,000 | yes | Other metal mines | Steelworks, Semiconductor works, Jewellers and luxury makers, Tank and artillery works and 1 more |
| Gold | industrial | kilogram | 9,000 | yes | Gold mines | Jewellers and luxury makers |
| Cotton and fibres | industrial | tonne | 1,300 | yes | Cotton and fibre farms | Clothing factories, Fashion houses, Jewellers and luxury makers |
| Rubber | industrial | tonne | 700 | yes | Rubber estates | Engine and parts works, Car works |
| Phosphates | industrial | tonne | 45 | yes | Phosphate quarries | Fertiliser works |
| Motor and heating fuel | industrial | tonne | 260 | yes | Refineries | Homes, Grain farms, Livestock farms, Fruit and vegetable farms and 25 more |
| Steel | industrial | tonne | 300 | yes | Steelworks | Oil fields, Gas fields, Machine works, Engine and parts works and 14 more |
| Aluminium | industrial | tonne | 1,550 | yes | Aluminium works | Engine and parts works, Car works, Aircraft works, Missile works and 1 more |
| Chemicals | industrial | tonne | 500 | yes | Chemical works | Grain farms, Cotton and fibre farms, Rubber estates, Coal mines and 23 more |
| Fertiliser | industrial | tonne | 140 | yes | Fertiliser works | Grain farms, Fruit and vegetable farms, Coffee and tea estates, Sugar estates and 3 more |
| Plastics | industrial | tonne | 800 | yes | Chemical works, Plastics works | Fruit and vegetable farms, Engine and parts works, Electrical works, Clothing factories and 9 more |
| Glass | industrial | tonne | 400 | yes | Glassworks | Furniture works, Household goods works, Drinks and tobacco works, Electronics works and 3 more |
| Cement | industrial | tonne | 60 | yes | Cement and glass works | Hydroelectric dams, Construction sector, Housing |
| Paper | industrial | tonne | 650 | yes | Paper mills | Homes, Furniture works, Household goods works, Food factories and 8 more |
| Machinery | industrial | thousand dollars | 1,000 | yes | Machine works | Grain farms, Livestock farms, Fruit and vegetable farms, Coffee and tea estates and 53 more |
| Engines and vehicle parts | industrial | thousand dollars | 1,000 | yes | Engine and parts works | Machine works, Car works, Tank and artillery works, Aircraft works and 3 more |
| Electrical equipment | industrial | thousand dollars | 1,000 | yes | Electrical works | Refineries, Coal power stations, Gas power stations, Hydroelectric dams and 32 more |
| Semiconductors | industrial | thousand chips | 600 | yes | Semiconductor works | Machine works, Engine and parts works, Electrical works, Electronics works and 7 more |
| Electricity | local | megawatt hour | 60 | no | Coal power stations, Gas power stations, Oil power stations and 3 more | Homes, Livestock farms, Fruit and vegetable farms, Coal mines and 44 more |
| Shops, food and personal services | local | thousand dollars | 1,000 | no | Shops and restaurants, Smallholdings and informal work | Homes, Airports and airlines |
| Business and financial services | local | thousand dollars | 1,000 | yes | Banks and offices | Homes, Grain farms, Livestock farms, Fruit and vegetable farms and 62 more |
| Transport | local | thousand dollars | 1,000 | no | Railways and haulage, Airports and airlines | Homes, Grain farms, Livestock farms, Fruit and vegetable farms and 56 more |
| Housing | local | thousand dollars | 1,000 | no | Housing | Homes |
| Telephones and internet | local | thousand dollars | 1,000 | no | Telephone networks | Homes, Software and media houses, Banks and offices, Trade centres and 2 more |
| Health care | local | thousand dollars | 1,000 | no | Hospitals | Homes |
| Schooling | local | thousand dollars | 1,000 | no | Schools and universities | Homes, Medicine works |
| Merchant shipping | local | thousand dollars | 1,000 | no | Ports | Trade centres |
| Small arms | military | thousand dollars | 1,000 | yes | Arms works | Army bases |
| Ammunition | military | thousand dollars | 1,000 | yes | Ammunition works | Army bases, Naval bases, Air bases |
| Armoured vehicles and artillery | military | thousand dollars | 1,000 | yes | Tank and artillery works | Army bases |
| Aircraft | military | thousand dollars | 1,000 | yes | Aircraft works | Airports and airlines, Air bases |
| Ships | military | thousand dollars | 1,000 | yes | Shipyards | Fishing ports, Oil fields, Ports, Naval bases |
| Missiles | military | thousand dollars | 1,000 | yes | Aircraft works, Missile works | Army bases, Naval bases, Air bases |

<!-- end:goods -->

Base prices are rounded prices of about 2000 written from general knowledge. They must be checked against a
published price table.

## Buildings and methods

Amounts are millions of dollars a year at base prices for one full level. A building has one method in
each group. *Second line* methods add to or take from the first. Most industry also has an automation
group: work by hand; assembly lines (800 fewer labourers, 300 more operators, for electricity and
machinery); robots (600 fewer labourers, 500 fewer operators, 200 more engineers, for more of both).

<!-- table:buildings -->

| Building | Limit | Method | Makes | Uses | Posts | Technology |
|---|---|---|---|---|---|---|
| Grain farms | arable land | Hand tools | grain 10 | — | farmers 4000, labourers 900, landowners 100 | — |
|  |  | Tractors and fertiliser | grain 48 | fertiliser 2.2, motor and heating fuel 4, machinery 2, business and financial services 1.4, transport 1 | farmers 3000, labourers 1400, technicians 400, landowners 100, managers 100 | tractors |
|  |  | Modern farming | grain 230 | fertiliser 9.5, motor and heating fuel 18, machinery 16, chemicals 10, business and financial services 14, transport 4.5 | farmers 2600, technicians 1500, labourers 400, engineers 200, managers 300 | modern farming |
|  |  | *Second line:* Grain only | — | — | — | — |
|  |  | *Second line:* Orchards and gardens | fruit and vegetables 9 | grain -2.4 | — | — |
| Livestock farms | arable land | Hand tools | meat and dairy 12 | — | farmers 4000, labourers 900, landowners 100 | — |
|  |  | Tractors and fertiliser | meat and dairy 62 | grain 5.5, motor and heating fuel 3, medicines 0.5, business and financial services 1.9, transport 1.2 | farmers 3000, labourers 1400, technicians 400, landowners 100, managers 100 | tractors |
|  |  | Modern farming | meat and dairy 260 | grain 27.5, motor and heating fuel 8, medicines 2.2, machinery 9, electricity 4, business and financial services 15.5, transport 5 | farmers 2600, technicians 1500, labourers 400, engineers 200, managers 300 | modern farming |
| Fruit and vegetable farms | arable land | Hand tools | fruit and vegetables 11 | — | farmers 4000, labourers 900, landowners 100 | — |
|  |  | Tractors and fertiliser | fruit and vegetables 50 | fertiliser 2.2, motor and heating fuel 3, machinery 2, business and financial services 1.5, transport 1 | farmers 3000, labourers 1400, technicians 400, landowners 100, managers 100 | tractors |
|  |  | Modern farming | fruit and vegetables 200 | fertiliser 6.5, motor and heating fuel 11, machinery 11, plastics 6, electricity 4, business and financial services 12, transport 4 | farmers 2600, technicians 1500, labourers 400, engineers 200, managers 300 | modern farming |
| Coffee and tea estates | arable land | Hand tools | coffee and tea 11 | — | farmers 4000, labourers 900, landowners 100 | — |
|  |  | Tractors and fertiliser | coffee and tea 34 | fertiliser 2.2, motor and heating fuel 2, business and financial services 1, transport 0.7 | farmers 3000, labourers 1400, technicians 400, landowners 100, managers 100 | tractors |
|  |  | Modern farming | coffee and tea 90 | fertiliser 4.5, motor and heating fuel 5, machinery 6, business and financial services 5.5, transport 1.8 | farmers 2600, technicians 1500, labourers 400, engineers 200, managers 300 | modern farming |
| Sugar estates | arable land | Hand tools | sugar 11 | — | farmers 4000, labourers 900, landowners 100 | — |
|  |  | Tractors and fertiliser | sugar 40 | fertiliser 2.7, motor and heating fuel 4, machinery 2, business and financial services 1.2, transport 0.8 | farmers 3000, labourers 1400, technicians 400, landowners 100, managers 100 | tractors |
|  |  | Modern farming | sugar 130 | fertiliser 6.5, motor and heating fuel 13, machinery 12, business and financial services 8, transport 2.6 | farmers 2600, technicians 1500, labourers 400, engineers 200, managers 300 | modern farming |
| Tobacco estates | arable land | Hand tools | tobacco 12 | — | farmers 4000, labourers 900, landowners 100 | — |
|  |  | Tractors and fertiliser | tobacco 40 | fertiliser 2.2, motor and heating fuel 2, business and financial services 1.2, transport 0.8 | farmers 3000, labourers 1400, technicians 400, landowners 100, managers 100 | tractors |
|  |  | Modern farming | tobacco 110 | fertiliser 4.5, motor and heating fuel 6, machinery 7, business and financial services 6.5, transport 2.2 | farmers 2600, technicians 1500, labourers 400, engineers 200, managers 300 | modern farming |
| Cotton and fibre farms | arable land | Hand tools | cotton and fibres 10 | — | farmers 4000, labourers 900, landowners 100 | — |
|  |  | Tractors and fertiliser | cotton and fibres 40 | fertiliser 3.2, motor and heating fuel 4, machinery 2, business and financial services 1.2, transport 0.8 | farmers 3000, labourers 1400, technicians 400, landowners 100, managers 100 | tractors |
|  |  | Modern farming | cotton and fibres 160 | fertiliser 8, motor and heating fuel 14, machinery 14, chemicals 9, business and financial services 9.5, transport 3.2 | farmers 2600, technicians 1500, labourers 400, engineers 200, managers 300 | modern farming |
| Rubber estates | arable land | Hand tools | rubber 9 | — | farmers 4000, labourers 900, landowners 100 | — |
|  |  | Tractors and fertiliser | rubber 28 | fertiliser 1.8, motor and heating fuel 1, business and financial services 0.8, transport 0.6 | farmers 3000, labourers 1400, technicians 400, landowners 100, managers 100 | tractors |
|  |  | Modern farming | rubber 60 | fertiliser 3.2, chemicals 3, machinery 3, business and financial services 3.6, transport 1.2 | farmers 2600, technicians 1500, labourers 400, engineers 200, managers 300 | modern farming |
| Forestry | forest | Axes and saws | timber 12 | — | labourers 4200, technicians 500, clerks 100, engineers 100, managers 100 | — |
|  |  | Chainsaws and lorries | timber 60 | motor and heating fuel 6, machinery 4, business and financial services 1.8, transport 1.2 | labourers 2400, technicians 2000, clerks 200, engineers 200, managers 200 | tractors |
|  |  | Harvesters | timber 260 | motor and heating fuel 22, machinery 24, business and financial services 15.5, transport 5 | labourers 800, technicians 3000, clerks 300, engineers 600, managers 300 | modern farming |
| Fishing ports | coast | Small boats | fish 13 | timber 0.4 | labourers 4200, technicians 500, clerks 100, engineers 100, managers 100 | — |
|  |  | Trawlers | fish 70 | motor and heating fuel 14, ships 4, business and financial services 2.1, transport 1.4 | labourers 2400, technicians 2000, clerks 200, engineers 200, managers 200 | tractors |
|  |  | Factory ships and fish farms | fish 220 | motor and heating fuel 28, ships 16, grain 7.5, business and financial services 13, transport 4.5 | labourers 800, technicians 3000, clerks 300, engineers 600, managers 300 | modern farming |
| Coal mines | deposit of coal | Hand mining | coal 12 | timber 0.4 | labourers 4200, technicians 500, clerks 100, engineers 100, managers 100 | — |
|  |  | Mechanised mining | coal 60 | motor and heating fuel 4, electricity 3, machinery 4, business and financial services 3.6, transport 1.8 | labourers 2400, technicians 2000, clerks 200, engineers 200, managers 200 | heavy plant |
|  |  | Large open pits | coal 330 | motor and heating fuel 20, electricity 14, machinery 24, chemicals 5, business and financial services 20, transport 10 | labourers 800, technicians 3000, clerks 300, engineers 600, managers 300 | modern mining |
| Iron ore mines | deposit of iron ore | Hand mining | iron ore 12 | timber 0.4 | labourers 4200, technicians 500, clerks 100, engineers 100, managers 100 | — |
|  |  | Mechanised mining | iron ore 66 | motor and heating fuel 4, electricity 3, machinery 4, business and financial services 4, transport 2 | labourers 2400, technicians 2000, clerks 200, engineers 200, managers 200 | heavy plant |
|  |  | Large open pits | iron ore 360 | motor and heating fuel 20, electricity 14, machinery 24, chemicals 5, business and financial services 21.5, transport 11 | labourers 800, technicians 3000, clerks 300, engineers 600, managers 300 | modern mining |
| Copper mines | deposit of copper | Hand mining | copper 13 | timber 0.4 | labourers 4200, technicians 500, clerks 100, engineers 100, managers 100 | — |
|  |  | Mechanised mining | copper 75 | motor and heating fuel 4, electricity 3, machinery 4, business and financial services 4.5, transport 2.2 | labourers 2400, technicians 2000, clerks 200, engineers 200, managers 200 | heavy plant |
|  |  | Large open pits | copper 380 | motor and heating fuel 20, electricity 14, machinery 24, chemicals 5, business and financial services 23, transport 11.5 | labourers 800, technicians 3000, clerks 300, engineers 600, managers 300 | modern mining |
| Bauxite mines | deposit of bauxite | Hand mining | bauxite 12 | timber 0.4 | labourers 4200, technicians 500, clerks 100, engineers 100, managers 100 | — |
|  |  | Mechanised mining | bauxite 64 | motor and heating fuel 4, electricity 3, machinery 4, business and financial services 3.8, transport 1.9 | labourers 2400, technicians 2000, clerks 200, engineers 200, managers 200 | heavy plant |
|  |  | Large open pits | bauxite 330 | motor and heating fuel 20, electricity 14, machinery 24, chemicals 5, business and financial services 20, transport 10 | labourers 800, technicians 3000, clerks 300, engineers 600, managers 300 | modern mining |
| Other metal mines | deposit of rare metals | Hand mining | other metals 13 | timber 0.4 | labourers 4200, technicians 500, clerks 100, engineers 100, managers 100 | — |
|  |  | Mechanised mining | other metals 72 | motor and heating fuel 4, electricity 3, machinery 4, business and financial services 4.5, transport 2.2 | labourers 2400, technicians 2000, clerks 200, engineers 200, managers 200 | heavy plant |
|  |  | Large open pits | other metals 360 | motor and heating fuel 20, electricity 14, machinery 24, chemicals 5, business and financial services 21.5, transport 11 | labourers 800, technicians 3000, clerks 300, engineers 600, managers 300 | modern mining |
| Gold mines | deposit of gold | Hand mining | gold 13 | timber 0.4 | labourers 4200, technicians 500, clerks 100, engineers 100, managers 100 | — |
|  |  | Mechanised mining | gold 60 | motor and heating fuel 4, electricity 3, machinery 4, business and financial services 3.6, transport 1.8 | labourers 2400, technicians 2000, clerks 200, engineers 200, managers 200 | heavy plant |
|  |  | Large open pits | gold 320 | motor and heating fuel 20, electricity 14, machinery 24, chemicals 5, business and financial services 19, transport 9.5 | labourers 800, technicians 3000, clerks 300, engineers 600, managers 300 | modern mining |
| Phosphate quarries | deposit of phosphates | Hand mining | phosphates 12 | timber 0.4 | labourers 4200, technicians 500, clerks 100, engineers 100, managers 100 | — |
|  |  | Mechanised mining | phosphates 60 | motor and heating fuel 4, electricity 3, machinery 4, business and financial services 3.6, transport 1.8 | labourers 2400, technicians 2000, clerks 200, engineers 200, managers 200 | heavy plant |
|  |  | Large open pits | phosphates 300 | motor and heating fuel 20, electricity 14, machinery 24, chemicals 5, business and financial services 18, transport 9 | labourers 800, technicians 3000, clerks 300, engineers 600, managers 300 | modern mining |
| Uranium mines | deposit of uranium | Hand mining | uranium 13 | timber 0.4 | labourers 4200, technicians 500, clerks 100, engineers 100, managers 100 | — |
|  |  | Mechanised mining | uranium 66 | motor and heating fuel 4, electricity 3, machinery 4, business and financial services 4, transport 2 | labourers 2400, technicians 2000, clerks 200, engineers 200, managers 200 | heavy plant |
|  |  | Large open pits | uranium 330 | motor and heating fuel 20, electricity 14, machinery 24, chemicals 5, business and financial services 20, transport 10 | labourers 800, technicians 3000, clerks 300, engineers 600, managers 300 | modern mining |
| Oil fields | deposit of oil | Ageing wells | crude oil 420 | steel 11, machinery 18, electricity 10 | labourers 2400, technicians 2000, clerks 200, engineers 200, managers 200 | — |
|  |  | Water and gas injection | crude oil 1100 | steel 12, machinery 55, chemicals 14, electricity 26, business and financial services 86, transport 33 | labourers 800, technicians 3000, clerks 300, engineers 600, managers 300 | oil recovery |
|  |  | Offshore and horizontal wells | crude oil 1700 | steel 20, machinery 170, chemicals 25, electricity 30, business and financial services 162, ships 20, transport 51 | labourers 800, technicians 3000, clerks 300, engineers 600, managers 300 | deep wells |
|  |  | *Second line:* Gas is burnt off | — | — | — | — |
|  |  | *Second line:* Gas is collected | natural gas 120 | machinery 14 | — | heavy plant |
| Gas fields | deposit of gas | Simple wells | natural gas 480 | steel 21.5, machinery 20 | labourers 2400, technicians 2000, clerks 200, engineers 200, managers 200 | — |
|  |  | Compressors and pipelines | natural gas 1200 | steel 24, machinery 70, electricity 24, business and financial services 92, transport 36 | labourers 800, technicians 3000, clerks 300, engineers 600, managers 300 | oil recovery |
|  |  | Offshore and shale wells | natural gas 1800 | steel 27.5, machinery 180, chemicals 40, electricity 30, business and financial services 158, transport 54 | labourers 800, technicians 3000, clerks 300, engineers 600, managers 300 | deep wells |
| Refineries | — | Simple distillation | motor and heating fuel 1560 | crude oil 1290, electricity 20, machinery 15, transport 31 | labourers 2000, technicians 2100, clerks 500, engineers 200, managers 200 | — |
|  |  | Cracking | motor and heating fuel 3160 | crude oil 2380, electricity 60, machinery 70, business and financial services 30, transport 63 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | refining |
| Coal power stations | — | Old boilers | electricity 210 | coal 73.5, machinery 8 | labourers 2000, technicians 2100, clerks 500, engineers 200, managers 200 | — |
|  |  | Modern boilers | electricity 620 | coal 137.5, machinery 34, electrical equipment 12, business and financial services 37, transport 18.5 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | turbines |
| Gas power stations | — | Steam turbines | electricity 300 | natural gas 165, machinery 10 | labourers 2000, technicians 2100, clerks 500, engineers 200, managers 200 | — |
|  |  | Combined cycle | electricity 900 | natural gas 380, machinery 50, electrical equipment 20, business and financial services 54, transport 27 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | turbines |
| Oil power stations | — | Diesel and heavy oil | electricity 260 | motor and heating fuel 165, machinery 10 | labourers 2000, technicians 2100, clerks 500, engineers 200, managers 200 | — |
| Hydroelectric dams | river | Dams | electricity 420 | machinery 30, electrical equipment 18, cement 5.5 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | — |
| Nuclear power stations | licence | Reactors | electricity 700 | uranium 30, machinery 70, electrical equipment 30, business and financial services 40 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | nuclear power |
| Wind and solar parks | — | Wind turbines | electricity 420 | electrical equipment 110, machinery 30 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | wind |
|  |  | Large parks | electricity 900 | electrical equipment 160, machinery 50, business and financial services 54, transport 27 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | cheap renewables |
| Steelworks | — | Old furnaces | steel 170 | iron ore 34, coal 29.5, electricity 12, machinery 6, transport 5, business and financial services 3.4 | labourers 2000, technicians 2100, clerks 500, engineers 200, managers 200 | — |
|  |  | Oxygen furnaces | steel 520 | iron ore 90, coal 49.5, electricity 36, machinery 36, chemicals 12, natural gas 5, transport 21, business and financial services 41.5 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | modern steel |
|  |  | Electric arc furnaces | steel 700 | iron ore 90, coal 20, electricity 110, machinery 60, other metals 31, natural gas 10.5, transport 35, business and financial services 126 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | electric steel |
| Aluminium works | — | Smelters | aluminium 520 | bauxite 60, electricity 170, chemicals 24, machinery 20, transport 15.5, business and financial services 10.5 | labourers 2000, technicians 2100, clerks 500, engineers 200, managers 200 | — |
|  |  | Large smelters | aluminium 980 | bauxite 110, electricity 270, chemicals 40, machinery 60, natural gas 14.5, transport 49, business and financial services 176.5 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | modern steel |
| Chemical works | — | Basic chemicals | chemicals 200 | crude oil 30, natural gas 24, coal 5.5, electricity 16, machinery 8, transport 6, business and financial services 4 | labourers 2000, technicians 2100, clerks 500, engineers 200, managers 200 | — |
|  |  | Petrochemicals | chemicals 760 | motor and heating fuel 140, natural gas 70, electricity 50, machinery 50, business and financial services 137, transport 38 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | petrochemistry |
|  |  | *Second line:* No other products | — | — | — | — |
|  |  | *Second line:* Plastics | plastics 220 | chemicals -100, motor and heating fuel 40, electricity 8 | — | petrochemistry |
| Fertiliser works | — | Small plants | fertiliser 150 | natural gas 34, phosphates 36, electricity 10, coal 5.5, transport 4.5, business and financial services 3 | labourers 2000, technicians 2100, clerks 500, engineers 200, managers 200 | — |
|  |  | Large ammonia plants | fertiliser 560 | natural gas 150, phosphates 108, electricity 30, machinery 36, transport 28, business and financial services 101 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | petrochemistry |
| Plastics works | — | Moulding | plastics 150 | chemicals 60, electricity 10, machinery 4, transport 4.5, business and financial services 3 | labourers 3400, technicians 1100, clerks 300, engineers 100, managers 100 | — |
|  |  | Large polymer plants | plastics 700 | chemicals 270, motor and heating fuel 40, electricity 44, machinery 40, transport 35, business and financial services 126 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | petrochemistry |
| Cement and glass works | — | Small kilns | cement 63 | coal 10, electricity 5, natural gas 1.3, transport 1.9, business and financial services 1.3 | labourers 3400, technicians 1100, clerks 300, engineers 100, managers 100 | — |
|  |  | Rotary kilns | cement 370 | coal 19, natural gas 39, electricity 30, machinery 24, transport 18.5, business and financial services 84 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | heavy plant |
| Glassworks | — | Small kilns | glass 63 | coal 10, electricity 5, natural gas 1.3, transport 1.9, business and financial services 1.3 | labourers 3400, technicians 1100, clerks 300, engineers 100, managers 100 | — |
|  |  | Rotary kilns | glass 370 | coal 19, natural gas 39, electricity 30, machinery 24, transport 18.5, business and financial services 84 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | heavy plant |
| Paper mills | — | Small mills | paper 80 | timber 11.5, electricity 8, chemicals 5, transport 2.4, business and financial services 1.6 | labourers 3400, technicians 1100, clerks 300, engineers 100, managers 100 | — |
|  |  | Large mills | paper 460 | timber 36, electricity 50, chemicals 34, machinery 34, natural gas 7, transport 23, business and financial services 83 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | heavy plant |
| Machine works | — | Workshops | machinery 55 | steel 12.5, electricity 3, transport 1.6, business and financial services 1.1 | labourers 3400, technicians 1100, clerks 300, engineers 100, managers 100 | — |
|  |  | Series production | machinery 230 | steel 16, electrical equipment 20, engines and vehicle parts 14, electricity 8, transport 9, business and financial services 37 | labourers 2000, technicians 2100, clerks 500, engineers 200, managers 200 | precision tools |
|  |  | Computer-controlled tools | machinery 560 | steel 15, electrical equipment 60, semiconductors 14, engines and vehicle parts 30, electricity 14, software and media 14, business and financial services 146, transport 28 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | computer control |
| Engine and parts works | — | Workshops | engines and vehicle parts 60 | steel 14.5, rubber 3, electricity 3, transport 1.8, business and financial services 1.2 | labourers 3400, technicians 1100, clerks 300, engineers 100, managers 100 | — |
|  |  | Series production | engines and vehicle parts 260 | steel 21, aluminium 6, rubber 10, plastics 10, machinery 12, electricity 8, transport 10.5, business and financial services 42 | labourers 2000, technicians 2100, clerks 500, engineers 200, managers 200 | precision tools |
|  |  | Electronic engines | engines and vehicle parts 600 | steel 18.5, aluminium 14, rubber 18, plastics 34, electrical equipment 40, semiconductors 10, machinery 40, electricity 14, business and financial services 129.5, transport 30 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | computer control |
| Electrical works | — | Simple equipment | electrical equipment 62 | copper 14, steel 5.5, plastics 4, transport 1.9, business and financial services 1.2 | labourers 3400, technicians 1100, clerks 300, engineers 100, managers 100 | — |
|  |  | Motors and switchgear | electrical equipment 260 | copper 27.5, steel 8, plastics 16, machinery 12, electricity 6, transport 10.5, business and financial services 42 | labourers 2000, technicians 2100, clerks 500, engineers 200, managers 200 | precision tools |
|  |  | Power electronics | electrical equipment 600 | copper 33.5, steel 6, plastics 34, semiconductors 35, machinery 36, electricity 12, business and financial services 156, transport 30 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | computer control |
| Semiconductor works | — | Older circuits | semiconductors 260 | chemicals 20, other metals 32, electricity 16, machinery 50, transport 8, business and financial services 5 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | microchips |
|  |  | Fine circuits | semiconductors 720 | chemicals 40, other metals 51, electricity 34, machinery 160, software and media 24, business and financial services 57.5, transport 29 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | fine chips |
| Clothing factories | — | Sewing workshops | clothes 34 | cotton and fibres 4.5, electricity 1, transport 1, business and financial services 0.7 | labourers 3400, technicians 1100, clerks 300, engineers 100, managers 100 | — |
|  |  | Mechanised mills | clothes 120 | cotton and fibres 14.5, chemicals 12, electricity 6, machinery 4, natural gas 1.2, transport 5, business and financial services 19 | labourers 2000, technicians 2100, clerks 500, engineers 200, managers 200 | precision tools |
|  |  | Fast production | clothes 300 | cotton and fibres 31, chemicals 40, plastics 14, electricity 12, machinery 16, business and financial services 54, natural gas 4.5, transport 15 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | computer control |
|  |  | *Second line:* Everyday clothes | — | — | — | — |
|  |  | *Second line:* Designer lines | designer clothes 60 | clothes -36, cotton and fibres 2.4, business and financial services 6 | — | fashion houses |
| Fashion houses | — | Tailors | designer clothes 42 | cotton and fibres 2.4, clothes 5, chemicals 1, transport 1.3, business and financial services 0.8 | labourers 3400, technicians 1100, clerks 300, engineers 100, managers 100 | — |
|  |  | Own collections | designer clothes 170 | cotton and fibres 15, clothes 15, chemicals 6, electricity 3, machinery 4, business and financial services 27, transport 7 | labourers 2000, technicians 2100, clerks 500, engineers 200, managers 200 | precision tools |
|  |  | World brands | designer clothes 360 | cotton and fibres 31.5, clothes 30, chemicals 12, electricity 6, machinery 8, business and financial services 94, software and media 9, transport 18 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | fashion houses |
| Furniture works | — | Joiners | furniture 36 | timber 3.6, steel 1.8, transport 1.1, business and financial services 0.7 | labourers 3400, technicians 1100, clerks 300, engineers 100, managers 100 | — |
|  |  | Series production | furniture 170 | timber 7.5, steel 4, plastics 14, glass 5, paper 3.3, electricity 5, transport 7, business and financial services 27 | labourers 2000, technicians 2100, clerks 500, engineers 200, managers 200 | precision tools |
|  |  | Flat packs | furniture 440 | timber 14, steel 5.5, plastics 46, glass 14, paper 11, chemicals 14, electricity 12, machinery 20, business and financial services 96.5, transport 22 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | computer control |
| Household goods works | — | Joiners | household goods 36 | timber 3.6, steel 1.8, transport 1.1, business and financial services 0.7 | labourers 3400, technicians 1100, clerks 300, engineers 100, managers 100 | — |
|  |  | Series production | household goods 170 | timber 7.5, steel 4, plastics 14, glass 5, paper 3.3, electricity 5, transport 7, business and financial services 27 | labourers 2000, technicians 2100, clerks 500, engineers 200, managers 200 | precision tools |
|  |  | Flat packs | household goods 440 | timber 14, steel 5.5, plastics 46, glass 14, paper 11, chemicals 14, electricity 12, machinery 20, business and financial services 96.5, transport 22 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | computer control |
| Food factories | — | Small mills and dairies | groceries 80 | grain 13, meat and dairy 10, fruit and vegetables 6, sugar 2.4, transport 2.4, business and financial services 1.6 | labourers 3400, technicians 1100, clerks 300, engineers 100, managers 100 | — |
|  |  | Canning and freezing | groceries 300 | grain 22.5, meat and dairy 27.5, fish 14, fruit and vegetables 20, sugar 5, paper 4.5, electricity 6, machinery 5, natural gas 3, transport 12, business and financial services 42.5 | labourers 2000, technicians 2100, clerks 500, engineers 200, managers 200 | precision tools |
|  |  | Convenience food | groceries 760 | grain 36.5, meat and dairy 78, fish 36, fruit and vegetables 44, sugar 8, paper 16.5, plastics 26, electricity 18, machinery 26, business and financial services 137, natural gas 11.5, transport 38 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | computer control |
| Drinks and tobacco works | — | Small breweries | drinks 60 | grain 7, sugar 3.2, glass 3, transport 1.8, business and financial services 1.2 | labourers 3400, technicians 1100, clerks 300, engineers 100, managers 100 | — |
|  |  | Large breweries | drinks 460 | grain 16, sugar 12, fruit and vegetables 22, glass 30, electricity 10, machinery 16, business and financial services 74, natural gas 4.5, transport 18.5 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | precision tools |
|  |  | *Second line:* Drinks only | — | — | — | — |
|  |  | *Second line:* Cigarettes | tobacco 80 | tobacco 20, paper 2.2 | — | — |
| Medicine works | — | Copied medicines | medicines 120 | chemicals 26, plastics 5, paper 2.1, electricity 3, transport 3.6, business and financial services 2.4 | labourers 2000, technicians 2100, clerks 500, engineers 200, managers 200 | — |
|  |  | Research medicines | medicines 900 | chemicals 90, plastics 20, paper 6.5, electricity 14, machinery 34, schooling 60, business and financial services 234, transport 45 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | biotech |
| Appliance works | — | Assembly | household appliances 80 | steel 12.5, electrical equipment 14, plastics 6, transport 2.4, business and financial services 1.6 | labourers 3400, technicians 1100, clerks 300, engineers 100, managers 100 | — |
|  |  | Series production | household appliances 420 | steel 20, electrical equipment 80, plastics 34, copper 5, machinery 20, electricity 10, business and financial services 33.5, transport 17 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | precision tools |
| Electronics works | — | Assembly from parts | consumer electronics 100 | semiconductors 30, plastics 8, electrical equipment 12, transport 3, business and financial services 2 | labourers 3400, technicians 1100, clerks 300, engineers 100, managers 100 | — |
|  |  | Televisions and telephones | consumer electronics 480 | semiconductors 96, plastics 40, electrical equipment 44, glass 14, machinery 22, electricity 10, business and financial services 38.5, transport 19 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | precision tools |
|  |  | *Second line:* Consumer devices | — | — | — | — |
|  |  | *Second line:* Computers | computers 260 | consumer electronics -90, semiconductors 56, software and media 24, plastics 10 | — | personal computers |
| Computer works | — | Assembly from parts | computers 110 | semiconductors 33, electrical equipment 13, plastics 7, steel 1.8, transport 3.3, business and financial services 2.2 | labourers 3400, technicians 1100, clerks 300, engineers 100, managers 100 | — |
|  |  | Own designs | computers 520 | semiconductors 119, electrical equipment 60, plastics 25, steel 2, electricity 5, software and media 25, business and financial services 93.5, transport 26 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | personal computers |
| Car works | — | Licensed assembly | cars 150 | engines and vehicle parts 50, steel 20, rubber 4, glass 3, plastics 4, transport 4.5, business and financial services 3 | labourers 3400, technicians 1100, clerks 300, engineers 100, managers 100 | — |
|  |  | Large series | cars 640 | engines and vehicle parts 190, steel 29.5, rubber 12, glass 12, plastics 26, electrical equipment 26, electricity 10, machinery 24, transport 25.5, business and financial services 51 | labourers 2000, technicians 2100, clerks 500, engineers 200, managers 200 | precision tools |
|  |  | Lean production | cars 1300 | engines and vehicle parts 390, steel 27.5, aluminium 8.5, rubber 20, glass 24, plastics 64, electrical equipment 74, semiconductors 14, electricity 18, machinery 66, business and financial services 234, transport 65 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | computer control |
| Jewellers and luxury makers | — | Craftsmen | luxury goods 60 | gold 32.5, other metals 4, transport 1.8, business and financial services 1.2 | labourers 3400, technicians 1100, clerks 300, engineers 100, managers 100 | — |
|  |  | Famous brands | luxury goods 420 | gold 144, other metals 30, cotton and fibres 3.6, business and financial services 70, transport 17 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | fashion houses |
| Software and media houses | — | Newspapers and film | software and media 110 | paper 10, consumer electronics 3, business and financial services 6 | clerks 2800, labourers 500, managers 1200, engineers 500 | — |
|  |  | Packaged software | software and media 640 | computers 40, telephones and internet 20, business and financial services 70, electricity 4 | clerks 2800, labourers 500, managers 1200, engineers 500 | personal computers |
|  |  | Online services | software and media 1100 | computers 90, telephones and internet 70, business and financial services 110, electricity 14 | clerks 2800, labourers 500, managers 1200, engineers 500 | internet |
| Arms works | — | Rifles and shells | small arms 80 | steel 12.5, chemicals 9, copper 5, transport 2.4, business and financial services 1.6 | labourers 2000, technicians 2100, clerks 500, engineers 200, managers 200 | — |
|  |  | Modern infantry arms | small arms 340 | steel 13.5, chemicals 34, copper 8.5, semiconductors 5, machinery 16, transport 13.5, business and financial services 54 | labourers 1400, technicians 2400, clerks 500, engineers 500, managers 200 | precision tools |
| Ammunition works | — | Rifles and shells | ammunition 80 | steel 12.5, chemicals 9, copper 5, transport 2.4, business and financial services 1.6 | labourers 2000, technicians 2100, clerks 500, engineers 200, managers 200 | — |
|  |  | Modern infantry arms | ammunition 340 | steel 13.5, chemicals 34, copper 8.5, semiconductors 5, machinery 16, transport 13.5, business and financial services 54 | labourers 1400, technicians 2400, clerks 500, engineers 500, managers 200 | precision tools |
| Tank and artillery works | — | Older designs | armoured vehicles and artillery 110 | steel 21.5, engines and vehicle parts 16, electrical equipment 4, transport 3.3, business and financial services 2.2 | labourers 2000, technicians 2100, clerks 500, engineers 200, managers 200 | — |
|  |  | Modern armour | armoured vehicles and artillery 460 | steel 21.5, engines and vehicle parts 60, electrical equipment 34, semiconductors 11, machinery 30, other metals 12, transport 18.5, business and financial services 61.5 | labourers 1400, technicians 2400, clerks 500, engineers 500, managers 200 | precision tools |
| Aircraft works | — | Licensed designs | aircraft 160 | aluminium 24, engines and vehicle parts 30, electrical equipment 14, transport 5, business and financial services 3.2 | labourers 2000, technicians 2100, clerks 500, engineers 200, managers 200 | — |
|  |  | Jet aircraft | aircraft 720 | aluminium 24.5, engines and vehicle parts 110, electrical equipment 80, semiconductors 17, other metals 26, machinery 40, software and media 14, business and financial services 129.5, transport 36 | labourers 1400, technicians 2400, clerks 500, engineers 500, managers 200 | jet engines |
|  |  | *Second line:* Aircraft only | — | — | — | — |
|  |  | *Second line:* Missiles | missiles 220 | aircraft -110, chemicals 20, semiconductors 11, electrical equipment 10 | — | rocketry |
| Missile works | — | Short-range rockets | missiles 150 | steel 11, aluminium 12, chemicals 16, electrical equipment 16, transport 4.5, business and financial services 3 | labourers 2000, technicians 2100, clerks 500, engineers 200, managers 200 | — |
|  |  | Guided missiles | missiles 620 | steel 8, aluminium 25, chemicals 50, electrical equipment 90, semiconductors 28, machinery 30, software and media 15, business and financial services 64, transport 25 | labourers 1400, technicians 2400, clerks 500, engineers 500, managers 200 | rocketry |
| Shipyards | — | Small yards | ships 60 | steel 16, engines and vehicle parts 6, transport 1.8, business and financial services 1.2 | labourers 3400, technicians 1100, clerks 300, engineers 100, managers 100 | — |
|  |  | Large docks | ships 420 | steel 44, engines and vehicle parts 50, electrical equipment 20, machinery 20, electricity 6, transport 17, business and financial services 67 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | precision tools |
| Construction sector | — | Hand labour | construction points 100 | cement 3, timber 1.5, steel 3.5, machinery 13, engines and vehicle parts 3, electrical equipment 3.5, transport 8, business and financial services 11 | labourers 3800, technicians 600, shopkeepers 400, engineers 100, managers 100 | — |
|  |  | Building machines | construction points 400 | cement 4, timber 2, steel 9, glass 4, plastics 4, motor and heating fuel 5, machinery 52, engines and vehicle parts 13, cars 12, electrical equipment 18, computers 5, business and financial services 75, transport 24 | labourers 2200, technicians 1800, clerks 300, shopkeepers 300, engineers 200, managers 200 | heavy plant |
|  |  | Prefabricated parts | construction points 860 | cement 3, timber 3.5, steel 8.5, glass 8, aluminium 3, plastics 11, motor and heating fuel 6, machinery 100, engines and vehicle parts 20, cars 35, electrical equipment 35, computers 32, software and media 60, business and financial services 210, transport 40 | labourers 1400, technicians 2000, clerks 400, shopkeepers 400, engineers 500, managers 300 | modern building |
| Shops and restaurants | people in towns | Street markets | shops, food and personal services 24 | groceries 1.2, transport 1 | shopkeepers 2600, labourers 2000, clerks 400 | — |
|  |  | Shops and restaurants | shops, food and personal services 140 | groceries 6.5, meat and dairy 1.8, electricity 5, transport 8, paper 1.1 | shopkeepers 1600, clerks 2000, labourers 1300, managers 100 | retail |
|  |  | Chains and shopping centres | shops, food and personal services 330 | groceries 11, meat and dairy 3.6, drinks 5, electricity 14, transport 24, computers 5, business and financial services 26 | shopkeepers 900, clerks 2500, labourers 1200, managers 400 | personal computers |
| Banks and offices | people in towns | Paper files | business and financial services 60 | paper 1.4, electricity 1 | clerks 2600, labourers 1200, managers 600, shopkeepers 600 | — |
|  |  | Telephones and computers | business and financial services 330 | paper 3.3, electricity 6, telephones and internet 14, computers 8, transport 6 | clerks 2800, labourers 500, managers 1200, engineers 500 | personal computers |
|  |  | Networked offices | business and financial services 660 | paper 2.8, electricity 10, telephones and internet 40, computers 22, software and media 40, transport 14 | clerks 2800, labourers 500, managers 1200, engineers 500 | internet |
| Housing | people | Simple homes | housing 60 | timber 1.4, cement 1.4 | labourers 3000, shopkeepers 1600, clerks 300, managers 100 | — |
|  |  | Blocks and houses | housing 800 | timber 3, cement 1.8, steel 2, electricity 8, business and financial services 40 | labourers 2400, shopkeepers 1400, clerks 800, managers 400 | retail |
| Railways and haulage | — | Lorries and buses | transport 60 | motor and heating fuel 13, engines and vehicle parts 5, cars 2 | labourers 2000, technicians 2200, shopkeepers 500, clerks 300 | — |
|  |  | Railways and motorways | transport 330 | motor and heating fuel 40, engines and vehicle parts 24, cars 14, steel 3, electricity 14, business and financial services 10 | labourers 1200, technicians 2600, clerks 800, engineers 200, managers 200 | heavy plant |
| Airports and airlines | — | Regional flights | transport 220 | motor and heating fuel 46, aircraft 30, shops, food and personal services 6 | labourers 2000, technicians 2100, clerks 500, engineers 200, managers 200 | — |
|  |  | Hub airports | transport 700 | motor and heating fuel 130, aircraft 110, shops, food and personal services 30, computers 6, business and financial services 40 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | jet engines |
| Ports | coast | Cranes and dockers | merchant shipping 60 | motor and heating fuel 9, ships 7 | labourers 4200, technicians 500, clerks 100, engineers 100, managers 100 | — |
|  |  | Container port | merchant shipping 420 | motor and heating fuel 60, ships 70, electricity 8, machinery 14, computers 3 | labourers 900, technicians 2600, clerks 700, engineers 500, managers 300 | containers |
| Telephone networks | — | Telephone exchanges | telephones and internet 110 | electrical equipment 16, copper 5, electricity 4 | labourers 2000, technicians 2100, clerks 500, engineers 200, managers 200 | — |
|  |  | Mobile networks | telephones and internet 640 | electrical equipment 80, consumer electronics 30, electricity 14, software and media 14, business and financial services 40 | clerks 2800, labourers 500, managers 1200, engineers 500 | mobile phones |
|  |  | Fibre and broadband | telephones and internet 980 | electrical equipment 120, consumer electronics 50, glass 10, electricity 24, software and media 40, business and financial services 60 | clerks 2800, labourers 500, managers 1200, engineers 500 | internet |
| Trade centres | coast or border | Merchants | trade capacity 50 | merchant shipping 8, transport 5 | clerks 2200, labourers 1400, shopkeepers 1000, managers 400 | — |
|  |  | Trading houses | trade capacity 260 | merchant shipping 30, transport 20, telephones and internet 6, computers 4, business and financial services 12 | clerks 2800, labourers 500, managers 1200, engineers 500 | containers |
| Hospitals | — | Clinics | health care 30 | medicines 2.5, electricity 1 | academics 1000, managers 600, clerks 1200, labourers 2200 | — |
|  |  | District hospitals | health care 180 | medicines 12, electricity 5, electrical equipment 5, groceries 2.4, paper 0.6 | academics 1200, managers 1200, clerks 1400, labourers 1200 | modern medicine |
|  |  | High-tech hospitals | health care 400 | medicines 35, electricity 9, electrical equipment 24, computers 6, groceries 4, business and financial services 12 | academics 1400, managers 1400, engineers 400, clerks 1200, labourers 600 | biotech |
| Schools and universities | — | Chalk and slates | schooling 26 | paper 1.4 | academics 3600, clerks 600, labourers 800 | — |
|  |  | Full schooling | schooling 180 | paper 3.8, electricity 4, computers 3, software and media 1 | academics 3800, clerks 700, labourers 500 | retail |
|  |  | Digital schooling | schooling 300 | paper 3.3, electricity 6, computers 14, software and media 12, telephones and internet 4 | academics 4000, engineers 200, clerks 500, labourers 300 | internet |
| Government offices | — | Registers and stamps | administration 100 | paper 2.1 | civil servants 3200, clerks 1400, managers 400 | — |
|  |  | Computer files | administration 220 | paper 3.3, computers 6, electricity 4, telephones and internet 6, business and financial services 8 | civil servants 3200, clerks 1200, managers 600 | personal computers |
|  |  | Online offices | administration 340 | computers 14, software and media 14, electricity 5, telephones and internet 14, business and financial services 12 | civil servants 3200, clerks 800, managers 700, engineers 300 | internet |
| Army bases | — | Conscript infantry | army strength 100 | small arms 3, ammunition 2, clothes 2, groceries 2.4 | soldiers 4700, officers 300 | — |
|  |  | Mechanised army | army strength 220 | small arms 8, ammunition 14, armoured vehicles and artillery 26, motor and heating fuel 8, clothes 3, groceries 5, transport 4 | soldiers 4400, officers 400, technicians 200 | precision tools |
|  |  | Networked army | army strength 400 | small arms 14, ammunition 28, armoured vehicles and artillery 64, missiles 12, motor and heating fuel 14, consumer electronics 14, clothes 4, groceries 5.5, transport 8 | soldiers 4100, officers 500, technicians 300, engineers 100 | computer control |
| Naval bases | coast | Coastal fleet | naval strength 100 | ships 24, motor and heating fuel 7, ammunition 3, groceries 2.4 | soldiers 4200, officers 400, technicians 400 | — |
|  |  | Ocean fleet | naval strength 300 | ships 130, motor and heating fuel 26, missiles 24, consumer electronics 14, groceries 5.5 | soldiers 3800, officers 500, technicians 500, engineers 200 | jet engines |
| Air bases | — | Older jets | air strength 100 | aircraft 40, motor and heating fuel 14, ammunition 4, groceries 2.4 | soldiers 3600, officers 600, technicians 800 | — |
|  |  | Modern air force | air strength 300 | aircraft 170, motor and heating fuel 36, missiles 34, consumer electronics 14, groceries 5 | soldiers 3000, officers 700, technicians 900, engineers 400 | jet engines |
| Smallholdings and informal work | free land | Own use and odd jobs | grain 1.6, fruit and vegetables 1, meat and dairy 0.6, timber 0.4, shops, food and personal services 1.4 | — | subsistence farmers 4900, landowners 100 | — |

<!-- end:buildings -->

Construction points, administration, trade capacity and the strength of the forces are not goods. They are
used by the owner of the building.

## Professions

<!-- table:professions -->

| Profession | Kind of work | Schooling needed, ‰ | Pay against a labourer |
|---|---|---:|---:|
| Capitalists | owner | — | 5.0 |
| Landowners | owner | — | 3.8 |
| Managers and professionals | professional | 600 | 3.0 |
| Engineers | professional | 700 | 2.5 |
| Academics and teachers | professional | 700 | 2.0 |
| Clergy | public | 300 | 1.1 |
| Civil servants | public | 400 | 1.6 |
| Officers | public | 500 | 2.1 |
| Shopkeepers and self-employed | owner | 150 | 1.5 |
| Clerks | service | 350 | 1.5 |
| Technicians and machine operators | industry | 250 | 1.5 |
| Labourers | service | — | 1.0 |
| Farmers | farm | — | 1.0 |
| Soldiers | public | — | 1.1 |
| Subsistence farmers and informal workers | farm | — | — |
| Bound workers | bound | — | 0.1 |
| Unemployed | idle | — | — |

<!-- end:professions -->

The population layer has eight jobs today. They become these seventeen, and the eight remain as groups for
display: the second column names the group. People outside the labour force stay dependants.

## Needs

Dollars a year for one person at base prices. Values between two columns are interpolated.

<!-- table:needs -->

| Need | Goods that can meet it (usual share, %) | Wealth 5 | Wealth 10 | Wealth 20 | Wealth 35 | Wealth 50 | Wealth 65 | Wealth 90 |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| Basic food | grain 20, groceries 45, fruit and vegetables 14, meat and dairy 14, fish 7 | 180 | 330 | 480 | 560 | 600 | 560 | 500 |
| Heating and power | electricity 45, natural gas 20, motor and heating fuel 15, coal 12, timber 8 | 25 | 60 | 130 | 260 | 420 | 600 | 850 |
| Clothing | clothes 100 | 20 | 55 | 130 | 280 | 420 | 460 | 480 |
| Housing | housing 100 | 40 | 140 | 520 | 1,700 | 3,600 | 7,000 | 16,000 |
| Household goods | household goods 40, furniture 40, paper 20 | 12 | 45 | 160 | 420 | 800 | 1,300 | 2,200 |
| Everyday services | shops, food and personal services 100 | 25 | 90 | 420 | 1,700 | 3,800 | 7,000 | 14,000 |
| Getting about | transport 70, motor and heating fuel 30 | 8 | 40 | 200 | 750 | 1,300 | 1,800 | 2,600 |
| Drinks and tobacco | drinks 55, tobacco 25, coffee and tea 20 | 10 | 35 | 110 | 260 | 420 | 600 | 1,000 |
| Health | health care 75, medicines 25 | 12 | 45 | 230 | 1,100 | 2,700 | 4,600 | 8,000 |
| Learning | schooling 85, paper 15 | 10 | 35 | 170 | 700 | 1,300 | 2,200 | 4,500 |
| Better food | meat and dairy 40, fish 15, fruit and vegetables 20, coffee and tea 10, groceries 15 | 0 | 12 | 120 | 420 | 850 | 1,500 | 3,200 |
| Staying in touch | telephones and internet 75, software and media 25 | 0 | 12 | 80 | 330 | 700 | 1,000 | 1,600 |
| Appliances and electronics | household appliances 35, consumer electronics 40, computers 25 | 0 | 10 | 90 | 330 | 700 | 1,100 | 2,000 |
| Cars | cars 100 | 0 | 0 | 60 | 480 | 1,300 | 2,600 | 5,500 |
| Leisure | shops, food and personal services 50, software and media 30, transport 20 | 0 | 0 | 60 | 420 | 1,300 | 3,200 | 9,000 |
| Insurance and banking | business and financial services 100 | 0 | 0 | 60 | 500 | 1,500 | 3,600 | 9,000 |
| Luxury | luxury goods 45, designer clothes 35, drinks 20 | 0 | 0 | 0 | 60 | 420 | 2,600 | 18,000 |
| **All** | | **342** | **909** | **3,020** | **10,270** | **22,130** | **41,720** | **98,430** |

<!-- end:needs -->

## Formulas

`clamp(x, a, b)` keeps x between a and b. All are to be whole-number formulas.

**Price.** For buy orders B and sell orders S in a market:
`target = base × (1 + 0.75 × clamp((B − S) / min(B, S), −1, 1))`. A price moves a fifth of the way there each week.
Shops, housing, transport, health care and schooling have a price in each province; everything else has one
in the market.

**Market access** of a province: `clamp(room / use, 0, 1)`. Every level of a building that sells to the whole
market uses one unit; each level of railways and haulage carries three†, and roads and ports carry the rest. At the opening
every province has a tenth to four tenths† more room than it uses, by its published infrastructure. Where the room
is used up, buildings get only that part of their goods in and out, investors build no more of them
there, and governments left to themselves put railways first.

**Goods received.** With `cover = min(1, S / B)`, each buyer gets and pays for `order × cover`. All payments for
a good go into one pot. Sellers share the pot in proportion to what they offered at their local price, so
nothing is lost or made between provinces. Unsold goods earn nothing.

**Output** of a building = `amount × levels × staff × input × throughput × local skill`. `staff` is filled posts
against all posts. `input` falls with the scarcest input, less for one that is a small part of the bill.
`throughput` is `1 + scale + technology + laws`; `scale` is 1% for each level above the first in a province, up
to 20%.† Inputs grow with throughput and skill as output does.

**Wear.** A level uses construction every year in proportion to what it cost to build. A building that cannot
pay for it loses levels. Levels without staff cost no upkeep; they are given up a little each month.

**Wages.** A building has one wage; a profession earns its multiple of it. Owners first want 7%† a year on what the
building cost. With posts that stay empty and more profit than that, the wage rises by 0.3% to 1.5% a week. Where a
province has nobody to spare and profit is a quarter above it, by up to 0.3%. With applicants waiting and less than half of it:
−0.2%. With losses and a reserve below a quarter: −1%, then dismissals. Officials follow private pay. Below what
people earn on their own account, or a third of the usual wage, it rises by 2%† a week, unless the business makes a loss. A business that earns money dismisses nobody because
some of its goods stay unsold: the price tells it soon enough.

**Output per worker** rises only when somebody pays for it. There is no yearly gain that comes by itself.

- *Better tools.* Investors choose for each building between more posts and better tools for those that are there, by the
  yearly return on the money. Of what better tools save in pay they count a quarter†, because wages follow. The same
  output costs a country at the front three times† as much in tools as in new buildings. A country far behind copies
  what others have worked out and pays little more than for new buildings: the cheaper, the more it imports and the better its adults are
  schooled. When it stops trading, schooling or investing, catching up stops.
- *Replacement.* Worn-out machines are replaced by those of today, and owners pay for that as wear. The new ones have what
  research has worked out since, and in a country behind the leaders up to 15%† more output, by what it is able to copy.
- *Research.* What a technology promises is an offer. The tools for it cost 70%† as much, and nothing changes until a
  building's owners have paid for them.
- *Methods.* A new main method is taken up when better tools have brought output per worker near what it promises. A second line of goods
  or automation is a building site that costs a quarter† of the building; firms start one if it earns 2%† a year or more. If
  the government fixes a method, it pays for the sites.

The skill of a building in 2000 only sets the opening. It moves through these causes alone.

**Hiring** each week in a province: posts are offered in order of pay. The unemployed come first, then people in
worse paid work who would gain at least a tenth. Only those who qualify can be hired: a profession asks for
schooling, and laws, papers and discrimination lower the number. At most a fifth of open posts fill in a week.

**Reserve and dividends.** Profit = sales − inputs − wages − wear − taxes. The reserve may hold ten weeks of
costs. The nearer it is to full, the more of the profit is paid to the owners; beyond it, all.

**What owners put back.** In 2000 it is the published investment of private owners. After a year they begin to follow what they
see: enough for buildings to grow with the number of people at work, and a third† of a point of growth more for each point that
buildings earn above 3.5%† a year. A habit takes about three years to change by half. State businesses keep the part of 2000.
What the state's programmes and decisions pay to businesses goes into their cash, by the size of their sales.

**Owners** hold levels: private people at home, a foreign country, the workers, the state. Dividends go to
owner professions at home or abroad, to the staff, or to the Treasury.

**Reinvestment.** Owners put a fixed part of their dividends into the investment pool, as in Victoria 3. The part is
set for each country at the start, so that investment matches the published figure, and moves with laws. A pool that holds more
than half a year of building takes no more and lends abroad. Savings also move, a little each month, towards countries where
businesses that sell to the whole market earn more; the poorest must offer 2%† a year more, because lenders trust
them less. Homes with more than twelve weeks of income saved lend the rest to the pool. A government left to itself
lends what it has beyond half as much again as its reserve.

**Spending.** People's needs at their wealth give a value for each need. Goods within a need split it by
`usual share × what the market offers / price`, so cheap and plentiful goods replace dear ones. Consumption
tax adds to the price. A country's habits (‰ for each need) are set at the start
and fade: each month they move a 240th† of the way to what people of the same wealth buy elsewhere.

**Governments left to themselves** move tax rates by at most 1% of the rate a month to keep eight weeks of spending in hand, give up
posts when deep in debt and add some when they have far more than they need.

**Land and deposits.** Farms, forestry, fishing, dams and mines need farmland, forest, coast, rivers or a deposit. A province has
more than it used in 2000 by an authored part: a tenth more for farmland, half more for oil, twice more for coal. A new site
needs what is left, counting what is already on the queue.

**Orders of a government.** It can order 1 to 20 levels of any building in its provinces, cancel a site or move it to the front, set
the construction budget from nothing to three times its size in 2000, and leave the rest of that budget to its officials or not. Ordered sites
are paid before those of the officials, and none is finished in less than 13 weeks. The levels it finishes belong to the state, and their
dividends go to the Treasury. It can fix the method of a kind of building, pay the losses of a kind, buy a business from its
owners, sell one, and set a duty or a subsidy for the import and the export of each good (−25% to 100%). A free market law forbids
subsidies and nationalisation, and a command economy forbids sales to private owners. Before each order the game shows its price
and what a level would earn at today's prices.

**New kinds.** One private site in eight† is a kind of building that the province does not have yet.

**Computer governments** look at their economy in one month of four†: they move the construction budget by a tenth with the state of the
Treasury, pay the losses of arms works, order what the country lacks and could make itself, and sell state businesses where the law favours markets.

**Research.** A technology opens methods (26 of them), offers a higher output, or lowers the use of a good, which spreads over
three years. National programmes for industry, energy and food are offers in the same way. What five governments have mastered
spreads to other countries that are rich enough, the sooner the more have it.

**The account of growth.** For each country and year the change of real GDP is split into people at work, buildings, tools and
methods, and use: how full buildings are, what they lack and what they sell. The four add up to the whole. Buildings and tools are
counted when a site opens, at base prices and with all posts filled. The Construction screen shows the last five years.

**Choice by class and province.** Orders of homes come from a lower, a middle and an upper class. Within a need the upper class
leans to dearer goods, and a province can have its own tastes. The opening is solved for the mix of classes of the first week.

**Health care and schooling** are ordinary goods. The state pays the public share of every bill.

**Wealth** (1 to 99) of each pop: each month +1 if income exceeds the cost of the next level's needs. If income
falls short, savings pay first, then −1. Living standard = wealth with changes for hunger, health and housing.
The expected standard follows it slowly and rises with schooling. Below it people turn radical, above it loyal.

**World market.** Each traded good has one world price by the same rule, from what trade centres offer and ask.
Every good flows both ways, because a German car is not a Japanese one: exports and imports start at their published
size and move week by week with the gap between home and world price after tariff, freight and exchange rate.
Trade centres earn a fee on each side of the border and the price gap. The fee starts at 4%† of the price; merchants who
lose money ask a hundredth more each month, those who cannot carry all that is wanted three hundredths more, and those who earn more than a twentieth of their sales a hundredth less, between 2% and 12%. Buyers of imports pay the fee and the
tariff on top. What the staff of the centres can carry limits the total: trade beyond it falls away by up to a tenth a week, and the
goods with the smallest gain in price go first. Merchants bring most of their own supplies, so an empty market at home does not stop imports.
Trade keeps its share of a market that grows. A twentieth of what a market sells stays there, or less where people at home use less:
nearly all the nickel of Cuba leaves.

**Customs unions.** Members bound by a customs union share one market: one price for each good, one exchange rate towards
the rest of the world, the mean of its members' by the size of their trade, and no merchants between them. On 1 January 2000 those are the European Union and Mercosur.
61.8% and 20.9% of the smaller side of their trade in each good stays inside. Building firms and local goods sell only at home. A country that
joins turns a part of its trade into home trade, by the members' part of the world's buying and selling; one that leaves
begins with the prices of the union and needs merchants again. The union has one tariff at its outer border, the mean of
what its governments set by the size of their imports.

**Tariffs** are paid by whoever buys imports. Customs collect 70%† of what is due. Partners in a free trade
agreement or bloc pay nothing, so the duty falls with their part of the world's exports.

**Sanctions, embargoes and war** close the road between two countries. Goods then go through others: if all sellers
of a good are out of reach its imports cost half as much again†, and in proportion if only some are. Exporters lose as much when buyers
are out of reach. The extra price stays with those abroad who carry the goods. A blockade stops up to 60%† of what the
trade centres can move. What was closed on 1 January 2000 is not counted again, because the trade of 2000 did without it already.

**Straits and pipelines.** What a closed strait, a dangerous sea lane or a shut valve keeps from a country that can be played counts in the same way
as sellers and buyers out of reach. Higher freight keeps 0.3%† of trade away for each percent, and power cuts lower the output of industry. What a supply contract promises is spared by lanes and quotas.

**Money between countries.** Imports are paid into one world pot and exports out of it. Savings flow from surplus to
deficit countries through the investment pools, about 1% less each year. Where a country bought more abroad in 2000 than
such loans explain, the rest is money sent to homes by relatives and donors. That money arrives first, and builders share what savers have left. The
exchange rate moves until trade agrees with that flow and with what governments receive from abroad beyond the interest they paid
abroad in 2000. Only what currencies are worth against each other counts, so their mean by trade stays at one. On the first day savers
lend just what the trade of the first week needs, and no currency has a reason to move.

**Construction.** Construction sectors turn goods and work into points. Points are sold like a good, to the
government's queue, the private queue and to buildings for wear. A project takes at most a set number a week. Nobody adds more than
a fifth† to a business before the last addition has opened. A site opens when 99.5%† of its points are there.

**Private investment.** Weekly, the pool ranks building types and provinces by expected yearly return on the
building cost and picks among the best few, only where hands and land are free. It also buys levels the
state sells and, with an investment treaty, builds abroad. A pool with more than half a year of building in hand takes no more of the profits and lends abroad.

**New money.** The central bank issues or withdraws a little each month, so that money grows with real output and
the price level returns to its aim. New money goes to the Treasury, or to the investment pool where the Treasury has more than
eight weeks of spending in hand. What a Treasury saves beyond that does not go round, so it does not count, and it is not
taken away. Too much money is taken back from the pool, but not because output fell: the bank goes by output of the last two years or that
of today, whichever is higher. A policy rate above the neutral one means less money and less building. Every dollar is recorded.

**GDP** = value added of all buildings at local prices, before wear. Real GDP uses base prices. By spending: homes,
investment, government, exports − imports. Both add up to the same number.

## Order of a week and a month

Every seventh day:

1. Buildings place orders from staff and methods; pops, government, construction and trade centres place theirs.
2. Each market adds up orders, moves prices and works out cover; the world market does the same.
3. Goods are paid for; wages, taxes, tariffs, dividends and reinvestment are paid.
4. Wages change; people are hired and dismissed.
5. Construction advances; the pool picks projects.

Every thirtieth day, after births and moves: wealth and living standard, expected standard, qualifications,
urban centres, closures, ownership, choice of methods by private owners and governments, statistics.

## Whose money

| Purse | Money comes from | Money goes to |
|---|---|---|
| Building reserve | sales, subsidy | inputs, wages, taxes, dividends |
| Pop savings | wages, dividends, pensions and benefits, money sent home | needs, taxes, loans to the state |
| Investment pool | reinvested dividends | construction points for private projects |
| Treasury | taxes, tariffs, dividends of state levels, borrowing | wages and goods of government buildings, benefits, construction, interest |
| Trade centre | the price difference | freight, tariffs, wages, owners |
| World account, one for each country | imports paid | exports paid, foreign dividends, interest and loans |

The sum of all purses changes only by money a central bank issues, which is recorded. A test should add up
every purse before and after each week.

## State

| Part | Contents | At 174 countries and 1,000 provinces |
|---|---|---|
| Building | type, levels by owner, methods, staff by profession, wage, reserve, last profit | 25,000 × 90 bytes = 2.3 MB |
| Market | members, price and orders of 61 goods | 160 × 1.5 kB = 0.24 MB |
| Trade centre | import and export of goods it trades | 700 × 0.4 kB = 0.28 MB |
| Province | infrastructure, land in use, local price differences | 1,000 × 0.4 kB = 0.4 MB |
| Pop | wealth and expected standard by profession; savings by community | adds about 2.5 MB to the population layer |
| Country | budget, taxes, pool, queue, history | 174 × 3 kB = 0.5 MB |

About 6 MB in a save. These are estimates and none is measured.

## The opening of 2000

For each country, in this order. Nothing here is a rule of play: it runs once.

1. Published GDP, its use (homes, government, investment, exports, imports) and exports and imports of each good
   give final demand. Needs by wealth split what homes buy.
2. Methods are picked by output per worker. They say what each good needs in inputs; solving that chain gives the
   output of every good that meets all demand.
3. Where output is published in tonnes, barrels or units, output is that figure, and the country's **use** of the good (‰)
   takes up the difference. Habits do the same for farming, industry and services, until published shares of value added are met.
4. Published employment by sector is spread over the buildings. **Local skill** is what is left: the output per
   worker that methods do not explain. So GDP, sector shares and employment all hold at once.
5. Provinces get levels by specialities, deposits, people and economy. Factories, mines and power stations of one kind
   stand together in a few provinces†; shops, offices, farms and building firms are everywhere.
6. A trial week is run eight times. Buildings whose good was short work better and those with unsold goods worse,
   until orders are met.
7. The state gets its part of each building (below). What it earns as an owner lowers the tax on dividends first and then
   the taxes on pay; the rest goes to homes. Tax rates and the part of dividends that is reinvested follow from the same accounts.
8. Transfers and the tax on pay are set so that homes earn what the accounts say they spend. Habits are then fitted
   to that income, with the average habit at 1, so that a level of wealth means the same in every country.

Everything opens at base prices with orders in balance. The books open on a trial week: profits are what businesses earn after
merchants, importers and builders are paid. How much of them is put back into building, and how much help homes receive, is
set so that the state neither saves nor borrows in the first week. Where even that is not enough, mostly in countries that
live from oil, the state opens with a surplus. A business that would lose money in the trial week pays up to a fifth less in each round. What a building costs is set so that wear is the published part of investment
(consumption of fixed capital, World Bank series NY.ADJ.DKAP.GN.ZS), but not less than 50%†: where little capital
stood, the published part is so small that building would cost almost nothing.

**State ownership.** For 26 countries in transition the private share of GDP is an estimate of the
[European Bank for Reconstruction and Development](https://www.ebrd.com/content/dam/ebrd_dxp/assets/pdfs/office-of-the-chief-economist/transition-report-archive/transition-report-2000/Transition-Report-2000-Employment-Skills-and-Transition-English.pdf)
(*Transition Report 2000*, table 2.1). For all other countries, China among them, the share of state businesses is
**authored**: no table that could be verified was found. How the share is spread over kinds of building is authored
everywhere: networks, oil and mines first, shops and farms last.

**Crops and ores.** Coffee, rubber, bauxite, phosphates and uranium are made only where output or trade of 2000 shows them, and
new estates of coffee and rubber can be planted only there. Most of what such a country sells on without making it is
taken off both its imports and its exports. So are ships that change only their flag. National accounts, not customs, say
how much a country trades in all.

A country with no published figure uses the shares of its income group. Data: `data/economy-2000.json` and
`data/economy-trade-2000.json`.

## What the old layers did, and what happened to them

The goods, factories, home markets and construction crews of the older layer are gone from the campaign. Fourteen groups of
goods remain as names for tariffs, sanctions, treaties and stories; their figures are sums over the new markets. The daily
accounts remain in the code for packs without a strategy layer, which must replay exactly. The table shows how much
depended on them. Counts are files that mentioned the part, found by text search on 25 December 2026 before the change.

| Old part | Strategy files | Screen files | Replaced by |
|---|---:|---:|---|
| `accounts` (treasury, households, firms, external) | 12 | 5 | Purses |
| Household groups | 12 | 6 | Pops |
| `report` (output, energy, food, services) | 8 | 6 | Building and market reports; cover of food and energy needs |
| Arrears | 12 | 13 | The new budget |
| Available cash | 21 | 15 | The new budget |
| Debt | 18 | 11 | The new budget, with the finance system |
| Fixed GDP: `gdp`, `bps`, `scale` (239 uses) | 75 | 8 read the definition | Present GDP; the figure of 2000 only where a fixed size is meant |
| `EffectKind::Income` (102 uses) | 25 | 4 | Budget lines |
| The 14 goods (752 mentions) | 78 | 9 | 61 goods; each old good maps to one new good for focuses, stories and events |
| National industry | 34 | 11 | Buildings |
| `PlainLabourMarket` | population layer | — | Posts and pay of buildings |

`rules.rs settle()` holds the old circuit: private income, income tax, service exports, public service pay,
welfare, maintenance, interest, arrears and household consumption. Its food and energy stocks, approval and
employment are read from the same function. Move the readers behind functions with today's meaning first
(present GDP, cash, debt, food and energy cover, size of industry, price of a good), then one system at a time.

### Sources of the opening

| Figures | Source | Licence |
|---|---|---|
| National accounts | World Bank, World Development Indicators; gaps from UN National Accounts Main Aggregates | CC BY 4.0; free to copy with citation |
| Military spending | CIA World Factbook 2000 to 2003, because SIPRI does not allow its series to be passed on. Rougher | Public domain |
| Farm, forest, fertiliser and paper output, fish | FAOSTAT | CC BY 4.0 |
| Coal, oil, gas | US Energy Information Administration | Public domain |
| Uranium, refinery output | UN Energy Statistics Database | Free to copy with citation |
| Electricity | Our World in Data, after Ember and the Energy Institute | CC BY 4.0 |
| Metals, phosphates, steel, cement | US Geological Survey, Minerals Yearbooks | Public domain |
| Trade in goods | CEPII, BACI HS92, release 202601 (Gaulier and Zignago, 2010) | Etalab Open Licence 2.0 |
| Trade inside the European Union and Mercosur | WTO, [International Trade Statistics 2001](https://www.wto.org/english/res_e/statis_e/its2001_e/chp_1_e.pdf), merchandise trade of selected regional integration arrangements | Two figures, cited |

Each figure is of 2000 or of the nearest year from 1996 to 2003, and the file records the year. Growth after 2000 is kept
apart and only checks long runs.

What to know about the figures:

- No open table was found for output of cars, machinery, chemicals, plastics, glass, electronics, medicines, clothes,
  furniture, ships and arms. The model derives these from demand and trade.
- Some goods add several products. Milk counts as 0.186 of its weight in meat; other metals are added at their prices of
  2000; iron ore is gross weight, so China's poor ore looks large.
- Taxes are those of central governments and cover 115 countries. Germany's leave out its states.
- Taiwan has output and trade but no national accounts, so its GDP of $310 bn is our estimate
  from a [published $288 bn for 1999](https://www.angrin.tlri.gov.tw/apec2003/Chapter6Ap3.pdf). Western Sahara, Guadeloupe,
  Martinique and Réunion have no accounts of their own and no economy here. Aluminium and gold are missing for some of
  the 24 powers, bauxite for the USA and refinery output for Italy.
- Hong Kong's trade should be read with China's. Trade of the Netherlands, Belgium and Singapore leaves out part of what
  passes through, and arms trade is understated.
- Which customs heading belongs to which good is an authored choice in `scripts/build_economy_trade.py`.

## Differences from Victoria 3

| Here | Why |
|---|---|
| Buyers receive no more than sellers sell | Goods and money must add up |
| Quantities are kept in value at base prices and shown in real units | Published output of 2000 can be used directly |
| A local skill in each building and a use of each good by country | Output per worker in 2000 differed more than methods explain |
| Better tools can be bought for the posts that are there, not only new levels | Rich countries of 2000 have nobody to spare for new posts, and most of their investment replaced or improved what stood there |
| Buildings wear out | Most investment of 2000 replaced old capital; without wear growth would never slow |
| Goods flow both ways between two countries | Published trade of 2000 cannot be shown otherwise |
| The central bank issues money by a rule | Money is conserved, and a growing economy needs more of it |
| Software and media cross borders; shops, health and schooling do not | Trade in services is otherwise missing |
| People have ages, papers and pensions | Asked for by the user and already built |
| Housing, health care, schooling, telephones and banking are needs | They are a large part of spending in rich countries |
| Full roads lower what a province's buildings bring in and send out; there is no separate price of each good in each province | A price for 50 goods in 1,000 provinces would cost much time and be hard to read |
| Tariffs and closed borders work on a good, not on each pair of countries | Trade runs between a country and the world market, as in the current game; pairs would need a second set of accounts |
| The first 5% of a missing input does not lower output | A gap of 3% in one of ten inputs would otherwise stop 3% of a factory; real works keep stores |
| Businesses of the state put the same part of profits into building as private ones | Their owner would otherwise have to order every machine by hand |
| The price of oil and gas reacts four times as strongly to a shortage or a glut | Nobody replaces them in a few weeks; with the plain rule a closed strait of Hormuz moved the price of oil by 6% |
| Exchange rates | They already exist, and trade needs them once money is conserved |

## The old accounts

The Treasury stays the one purse that every other system pays from. In the newest campaign the other three old
accounts (homes, firms, abroad) no longer run a circuit of their own. What older systems pay into them during a
week is taken over by this economy at the next step as an order, a transfer or a payment abroad, and what
they take out is charged the same way. The old daily report is filled from the new markets.

How the settings of a government act: the tax setting and the quality of the tax offices move all rates in proportion.
The budget for services moves the size of offices, schools and hospitals towards its share of the opening level, up by at
most 1.1% and down by at most 1.7% every four weeks. One point of welfare is one per cent of output in transfers.
Governments run by the computer also adjust their rates a little every month to keep eight weeks of spending in hand;
the player's rates move only by order. Bills that the Treasury cannot pay are shown as arrears and are met first when
money comes in; a state more than four weeks of revenue behind pays only a part of its wages, benefits and orders. Computer governments save only with a deficit above 3% of output or less than two weeks of spending in
hand, and take cuts back when the Treasury is full. People measure their purchases against the average of
what they have known, and after a year against that of the last year. Polls take work, pay and prices from this
economy alone. Regions have no budgets of their own in these campaigns. At the opening, transfers are lower by the interest on the debt and by 1% of output, which is left for the
government's own programmes; that split is authored.

Costs of orders, limits of debt and the weight of a power are measured by its yearly output. That figure appears once
a year, as published output does, so a price that was quoted or stored stays right in between. It is the output of
2000 times the growth of this economy at market prices.

## Interface to the population

`EcoPops` in `strategy/economy/people.rs`: heads by province and profession, fill posts at a given
pay, receive income, orders for given prices, pay the bill, lend savings, whether people are to spare, sum of savings.
`EcoPeople` in the same file stands in until the population layer has professions and wealth.

## Screens

| Where | What it shows and orders |
|---|---|
| Industry, Buildings | Every kind of building with levels, staff, cash and profit. A kind opens its methods, subsidy, provinces, and for each province what holds it back, its accounts, an extension with a forecast, and its owner |
| Industry, Market | All goods by group with price against the usual price, orders and trade. A good opens its price at home and abroad, who makes it, who uses it, the provinces that make it and its duties |
| Industry, Construction | Sites of the state and of investors in one queue, the building budget, and where one more level would earn most |
| Industry, Deals and sanctions; Energy | As before |
| Treasury | The weekly budget of the state above the older list of single payments |
| Provinces | Buildings that stand there, jobs, share of the economy, and the best sites |
| Map | Province industry, Industry, Market (price of the chosen good) and Resources (who sells and buys it) |

A good or building named on one page opens its own page. Alerts name a scarce good and a trade that is running out of cash.
Prices are kept every four weeks for four years. On the first day there is no past week, so sales and profits start empty.

## Progress

| Stage | State |
|---|---|
| A design | Done |
| B core loop | Part of every campaign with a population: 182 countries take a step each week, the 174 that can be played with full accounts, and follow borders and the number of people. It adds 6.6 MB to a save |
| C pops' spending | Stand-in people spend; the population layer is not joined |
| D world market | Done: trade, exchange rates, lending, customs unions, tariffs, free trade, sanctions, embargoes, blockades and market access. Tariffs on a group of goods count for each good that has no duty of its own |
| E construction and investment | Done: orders for sites, methods, owners, subsidies and duties, computer governments that use them, limits of land and deposits, research. Roads, ports and grids ordered for a province widen market access, trade centres and power stations |
| F state budget | The Treasury of the 174 countries that can be played and the economy are one purse: taxes, services, transfers, interest and every payment of other systems. The older daily accounts no longer run. Costs, debts and power follow the output published each year. |
| G opening of 2000 | Done for all countries: output, trade, employment, owners, incomes. The gaps are named below |
| H screens | Done, described below. The older goods layer is gone |
| I long runs | Ten-year runs are used for tuning; table below |

Not in the model yet: land tax and dividends to foreign owners.

The published use of a good can cost a business more than it earns, as crude oil did in the refineries of more than a third of the provinces that have one. The opening
then has it use no more than 97%† of what it makes pays for, and the world trades 7% less crude oil than the published figures say.

The first week makes within 10% of the published GDP in 165 of 182 countries and within 25% in 13 more. Four make more than
that: Palestine, Equatorial Guinea, Lesotho and Timor-Leste, the last almost twice as much.

Growth of ten years in a whole campaign, 2001 to 2010, with 174 countries that govern themselves and an idle player in New Zealand, in
per cent a year. Real growth is the World Bank's for 2000 to 2010 and never an input. Three campaigns that differ only by their seed:

| GDP a head in 2000 | Countries | Game, median in three campaigns | Real, median | Game, lowest and highest |
|---|---|---|---|---|
| under $800 | 61 | 5.0 to 5.4 | 5.2 | −1.7 and 13.2 |
| $800 to 3,000 | 47 | 4.4 to 4.7 | 4.5 | −2.3 and 10.9 |
| $3,000 to 10,000 | 29 | 2.9 | 3.7 | −1.5 and 8.5 |
| over $10,000 | 37 | 2.0 to 2.2 | 2.1 | −0.8 and 8.3 |

Half of all countries lie within 1.7 to 1.9 points of their real growth, half further away. The order from poor to rich holds, but which
country in a group grows fast is mostly the game's own: the correlation with the real figures is 0.3. Between the three campaigns the
same country differs by 0.8 points at the median. No government ends with an empty Treasury.

What growth came from in one campaign, mean of nine years, in points of per cent. The parts are means of yearly accounts and need not add
up exactly to the yearly growth between two dates:

| Country | Growth, three campaigns | Real | People | Buildings | Tools and methods | Use |
|---|---|---|---|---|---|---|
| United States | 1.4 to 1.8 | 1.8 | 1.2 | −0.2 | 1.4 | −0.6 |
| Germany | 0.6 to 0.8 | 0.9 | −0.1 | 0.5 | 0.8 | −0.8 |
| Japan | 0.1 to 0.4 | 0.6 | −0.1 | 0.5 | 0.8 | −0.7 |
| Britain | 1.4 to 1.6 | 1.5 | 0.5 | 0.1 | 1.0 | −0.2 |
| Korea | 3.3 to 3.4 | 4.7 | 0.1 | 0.8 | 2.9 | −0.1 |
| China | 3.8 to 4.4 | 10.6 | 1.2 | 1.0 | 2.5 | −0.4 |
| India | 5.4 to 6.2 | 6.8 | 2.6 | 1.1 | 2.8 | −0.8 |
| Brazil | 1.8 to 2.1 | 3.7 | 2.1 | −0.8 | 1.0 | −0.3 |
| Russia | 1.9 to 2.6 | 4.9 | 0.3 | 0.4 | 1.4 | −0.4 |
| Ukraine | 1.0 to 1.7 | 4.5 | −0.1 | 0.7 | 1.6 | −0.8 |
| Poland | 3.4 to 4.6 | 3.8 | 0.4 | 0.7 | 2.4 | 0.1 |
| Saudi Arabia | 2.9 to 3.3 | 3.9 | 1.7 | −0.5 | 1.3 | 0.3 |
| Nigeria | 2.2 to 3.5 | 8.0 | 3.2 | −2.2 | 1.7 | −0.3 |
| Indonesia | 7.0 to 8.2 | 5.2 | 2.0 | 2.1 | 5.7 | −2.9 |
| Vietnam | 11.3 to 13.2 | 6.6 | 2.4 | 3.5 | 6.9 | −0.9 |
| Turkey | 1.8 to 2.7 | 4.3 | 1.7 | −1.0 | 1.0 | −0.3 |
| South Africa | 2.9 to 3.4 | 3.5 | 3.0 | −1.8 | 0.9 | 0.2 |

These tables come from the code before the last corrections to exchange rates, exports and the lending of the opening. One campaign of
eleven years with them gave medians of 5.5, 4.4, 3.1 and 2.0 for the four groups.

A campaign of thirty years on the earlier code collapsed after year 23: all exchange rates had fallen together until the prices of the
world stood at the end of their band, and the output of the world lost a quarter. With the mean of the rates held at one, the same campaign continued
from year 20 grew from 136% to 169% of the output of 2000 by year 24. A whole campaign of thirty years on the corrected code has not been played yet.

Prices follow the plain rule of Victoria 3. A rule three times as steep left 0.9% of the orders without goods after ten years, the plain
one 1.8%, with no price at the edge of its band. That is no failure, so the plain rule stays; with the later changes to wages and lending about 3% go without. Oil and gas are the
exception: a quarter more orders than offers takes them to the end of the band, because nobody replaces them in a few weeks.

Known faults:

- About a third of the provinces with a refinery still open with one that loses money.
- São Tomé and Príncipe jumps: its output rose by half in a single year of one campaign. An economy of its size hangs on a few buildings.
- China grows by 4% where it really grew by 10.6%, and Nigeria by 2% to 4% instead of 8%. Nigeria's savings go abroad, as in 2000, and
  China gets no more from a new building than other countries do.
- Vietnam grows twice as fast as it did: it puts two fifths of output into building, its tools are cheap to copy, and with twenty million
  people on small plots wages do not follow. Indonesia, Belarus, Azerbaijan and Turkmenistan are too fast as well.
- Serbia, Libya, Iraq and Romania stand still or shrink.
- Countries that live from one mine are fragile: a strike of eight weeks in the one industry that exports costs Botswana 15% of a
  year's output, since strikes stop a whole group of goods in a whole country.
- Buildings are used less in the first ten years ("use" above). Measured: the campaign opens with every post manned and everything sold;
  within a year about 4% of posts stand empty and 2% to 5% of the goods find no buyer. After that it goes on only where everyone already
  has work: the USA has 11% more posts after ten years but 1% more people in them, so 9% are empty. In China and India, where people
  still come from work on their own account, 98% stay manned.
- Over thirty years a government left to itself can take too much: Brazil's reaches almost half of output.
