# Grand-strategy campaign

The default desktop campaign adds a strategy layer to the integrated government
and economy model. It uses content/rules 42 and snapshot format 43, in
[`data/initial-2000-grand-strategy.json`](../data/initial-2000-grand-strategy.json).
Earlier packs keep their exact definitions and replay behaviour, and the terminal
client still starts the rules-38 pack unless you pass `--content`.

**Every strategy value is authored for play.** Force points, opinions, regional
weights, leanings, focus effects and event outcomes are design values, not
historical measurements. Dated events use well-known occasions as prompts; their
choices and consequences are fictional.

## The loop

1. Pick one of 24 powers, an ambition and a difficulty.
2. Follow your country's **[national focus tree](focus-trees.md)**: one focus at a time, with paths that rule
   each other out and missions to claim.
3. Post **envoys** to smaller states. A large enough share brings a state into your
   sphere, which adds reach and strategic income. Rivals compete for the same states.
4. Keep a **coalition** of interest groups behind you and pass laws through it.
5. Build **industry**, research new technology and trade on a shared world market.
6. Bargain over **treaties**, press demands in **crises** and vote in the world council.
7. Fight on **fronts** when bargaining fails, and settle for terms you can defend.
8. Keep the country fed, solvent and governable. Strategy costs are paid from the
   same Treasury as every ministry programme.
9. Steer by your **ambition**. It is a long-term aim, not a finish line: every day with all
   its goals met counts towards ten years, days without them count back, and the world
   goes on afterwards.

## Systems

| System | What it does | Limits |
|---|---|---|
| [Playable countries](playable-countries.md) | 24 powers; Italy, Turkey, Pakistan, Poland, Ukraine, Finland, South Korea, Canada and Egypt are added to the first fifteen | Their numbers for play are authored; Pakistan has only eight provinces |
| [Countries built from tables](world-countries.md) | 150 more countries as full nations with provinces and a focus tree, 12 of them their own | Provincial shares and peoples are estimates; no stories of their own; 138 share one focus tree |
| Standing | Ranks powers by economy, military, reach, prestige and society | A game score, not a measure of national power |
| [The world of 1 January 2000](start-of-2000.md) | Names, capitals, flags, election dates and scheduled events of the start, and later names that still work in a search | Outlines of countries are modern |
| [National focus trees](focus-trees.md) | A plan for each country with choices, missions, letters and national spirits | Regional states have none; authored, not a forecast |
| [Statecraft](statecraft.md) | Opinion, trust, favours, infamy, treaties by article, crises, assembly votes, a secret service with officers, estimates and operations | No treaty texts; only trade deals are ratified; smaller states do not negotiate |
| [International organisations](organisations.md) | 23 real ones of 2000 with members, charters, votes, entry and exit, new ones of your own, steps from market to federation | No observers, secretariats or agencies; effects on smaller states are few |
| Influence | Shares in 156 smaller states, spheres, stability, interventions | An abstract percentage. It does **not** satisfy P23-08, which asks for influence built from concrete dependencies |
| [Politics](politics.md) | Interest groups, legitimacy, 108 laws in 26 fields, the legislature and its votes, movements, unrest, coups and revolutions for elected and closed systems | No individual legislators or regional politics |
| [Industry and research](industry-and-research.md) | 14 goods, construction, methods, tariffs, quotas, embargoes, 131 technologies, great projects | One world market |
| [Provinces](provinces.md) | 323 provinces with infrastructure, room, specialities and mood; building sites, roads, ports and grids, foreign works | Industry of smaller states stays national; numbers are authored |
| [Cities](cities.md) | Up to three real cities in every province: size, growth, ruins, renaming, small models on the map | Town population is an estimate; cities do not change output yet; numbers are authored |
| [Energy and trade routes](energy-and-routes.md) | Ten sea passages that can be threatened or closed, escorts, mines and detours; oil and gas pipelines with transit states, valves and fees; an electricity mix, power stations and power cuts | Smaller states have no power supply of their own; shares and costs are authored |
| [Home markets](economy.md) | A home price per good, buyers with reasons, pay, strikes, private building, business cycles, price caps, subsidies, rationing and ownership | Companies have no names; smaller states trade at the world price |
| [Public finance](public-finance.md) | Bonds by term and holder, moving rates, a credit rating, the central bank, default, settlement and rescue, loans between states, wealth funds | Smaller states have no debt |
| [Currencies and prices](currencies-and-prices.md) | Exchange rates, reserves, fixed and floating rates, currency crises, the euro, inflation with its causes, wages and strikes, price controls, currency reform | Smaller states have no currency; one shared currency |
| [Trade and sanctions](trade-and-sanctions.md) | Sanctions by measure, reason and demand, joint embargoes, trade deals with votes at home, disputes | Trade between two powers is an estimate; smaller states take no part |
| [War](theatres-of-war.md) | Fronts, orders, formations, commanders, equipment, fuel, doctrine, blockades, occupation, peace terms, a nuclear ladder | No units moving between provinces |
| [Land and loyalty](provincial-war-and-rebellion.md) | War by province: objectives, occupation, resistance, liberation, provinces at the peace table; anger, uprisings, civil wars and help from abroad | At most two provinces in one peace; a country without any government and several rebel armies at once are not expressed; numbers are authored |
| [Disasters, epidemics and climate](shocks.md) | Earthquakes, storms, floods, droughts, heat, fires and volcanoes by province; protection paid for years ahead, relief and help from abroad; epidemics that start and spread by themselves, rules of daily life, vaccines; warming and carbon policy | Risks are averages of large cells |
| [Nuclear weapons](nuclear.md) | Three legs, policy, launch authority, doctrine, programmes, treaties and inspections, sanctions, standoffs, false alarms, use and its aftermath | Abstract strengths; no weapon types, sites or yields |
| [Population](population-design.md) | People by province with age, work, people, faith and papers; births, deaths and ageing; moving to town and abroad; border guards, visas, refugees, exit bans; pensions; forced labour laws | Jobs and pay come from industry levels and budgets; war deaths are abstract |
| [Union and statehood](unions.md) | Smaller states that associate, join or leave by agreement; unions, federations and mergers of powers with votes at home, common powers, cohesion and secession | No purchase or lease of land; one shared currency in the world |
| [Share and house price bubbles](price-bubbles.md) | Prices that overheat from cheap credit, growth and light supervision, with warnings, bank rules and a levy; a crash only where a bubble was left to grow | Authored values; no single companies or cities |
| [Stories](stories.md) and decisions | Chains of decisions for every power, every system of rule and the whole world, with price, odds and reasons shown before you choose | Authored fiction; consequences only through existing systems |

AI governments give the same strategy orders through the same validated command
handler as the player. World decisions are deterministic and replayable.

## Controls

Click a power to open diplomacy, or a smaller state to open influence. The icon rail on
the left opens the ministries; point at an icon for its name and its letter key, or press
the arrow at the foot of the rail to show all names. Pennants under the top bar are alerts
and open the screen that resolves them. The panel at the top right tracks what is under
way; click a heading to fold it. Space plays and pauses, 1 to 5 set the speed, Escape
sets a decision aside, closes an announcement or closes the open screen; on the bare map it
opens the game menu, with saving, loading, settings and the way out. **Switch country** there
lets you lead another government from the same day on, while the computer takes over the one you
leave. When pennants run out of room, a numbered one
opens the rest. Alt with 1 to 6 picks a map mode, the full stop flies to the next
trouble spot, and F10 hides everything but the map until you press it or Escape again.

### Cheat console

The key left of 1 (`` ` `` on a US keyboard), or **Cheat console** in the game menu, drops a terminal over the
map and stops the clock. Type `help` for the list and `help money` for one command. Among
them are `money 50` (billions), `influence 1000`, `army 20`, `nukes 10`, `focus`, `research`,
`build`, `win`, `annex France`, `tag Japan` and `yesmen`, which makes every government accept
your proposals. Country names may be shortened, and `find` looks up names and codes. Up and Down
bring back earlier lines, Tab finishes a command, and Escape or the same key closes the console.

A cheat is an order like any other: it stands in the campaign's record, so saved games and
replays carry it, and only the player can use one. In the terminal game, put `cheat` before the line.

### Finding your way

- **Guided tour.** Offered on the opening card and in the Guide. Thirteen short steps point at
  the real buttons, follow what you actually do and fit the way the country is ruled. Leave
  at any step and pick it up later from the Guide. Progress is kept in
  `saves/first-hour.progress`, outside the campaign.
- **What now?** The plate under the pennants lists up to five useful next steps, each with its
  reason. Click one to go there, or the heading to fold it.
- **Why this number?** Point at a number in the top bar to see what makes it up and what
  would change it. The Guide holds a searchable list of the game's words and the keys.
- **Country briefs.** The main menu rates how hard each start is and names its main problems
  and a first plan. These ratings are design judgements, not measurements.
- **Saves.** The game saves itself every 30 days and keeps the four newest copies of a
  campaign and three January ones. It asks before loading or quitting would lose unsaved days.
- **Stopping the clock.** The Campaign menu chooses what may stop the game: decisions and danger
  (the default), only what you must answer, or all important news. Danger means the start or end of
  your own war, a crisis or demand addressed to you, a revolt, a coup or a fallen government.
- **Other news.** Important news that does not stop the clock passes by as a short line beside the map
  and fades after nine seconds. Point at a line to keep it, click it to open the page it is about. The
  Campaign menu can send this news to the chronicle only.

### Map modes

The chooser groups the modes, and the map desk in the lower right corner keeps common ones a click away.
Click or drag on its small world map to travel.
They cover politics (Political, Terrain, Natural hazards, Spheres, Relations, Organisations, Crises, Infamy, Embassies,
Government type, Intelligence, Unrest, Province mood, Standard of living, Peoples, Net migration, Epidemics),
economy (Industry, Province industry, Infrastructure, Market, Resources, Technology, Credit, Currencies), war (War fronts, Supply, Nuclear) and the published statistics
(Approval, Needs, Debt). A legend explains every mode that needs one. Land held by a foreign army is
striped in the holder's colour in the Political mode. Provinces that changed hands for good
take their new owner's colour there.

Small plates on the map mark unrest, crises, flashpoints, sanctions, market shocks, your envoys
and embassies, great projects and building sites. Point at one to read it, click to open its panel.
More appear as you zoom in. The Industry, Resources and Supply modes also draw the largest trade of
the selected power as streams; a button beside the modes shows them everywhere.
[Global map presentation](map-presentation.md#living-marks) has the details.

In the terminal, load the pack with `--content data/initial-2000-grand-strategy.json`,
then use `strategy`, `rank`, `quote JSON` and `order JSON`.

## Rebuilding

`python3 scripts/build_grand_strategy_world.py --check` verifies the generated pack.

## What to expect from a long game

Nine worlds were left to run for thirty years with an idle player, each as a different country. All
reached the end of 2029 without an error. Each saw 6 to 12 wars between powers. Other governments
ended with 59 to 78% approval, inflation of 0 to 9% and debt of 7 to 89% of GDP, and had finished 36
to 51 national focuses. Idle players ended with 11 to 65% approval; their focus trees stood still and
several lost all credit. North Korea finished a nuclear weapon in some worlds and gave up in others.
These are observations, not guarantees. Known rough edges:

- The United States starts most wars between powers, usually against Iran or Cuba. Britain, China,
  Saudi Arabia and Iran start some.
- Most national agendas are finished after about fifteen years, and few laws change after the first
  ten. Focuses go on longer.
- Fragile states such as Cuba and Iran can fall to a revolution if you do nothing.
- Coalitions against an aggressor are rare.

## What comes now and what comes later

Money moves at once. What it buys takes time. The policy page lists both before you commit, and
"Still to be felt" lists what is on its way.

| Decision | At once | Later |
|---|---|---|
| Income tax | Revenue and take-home pay | Employers cut or add jobs over one to two years. The effect fades over decades as the economy grows around the rate |
| Public services | The cost | Schools and clinics improve over two to three years, which moves approval and research. Cuts are felt sooner. Health, births and deaths follow over five to ten years |
| Welfare | Benefits paid to households | Health, births and deaths, more weakly |
| Medical research | Its usual bonuses | Health improves over years, which can make up for smaller budgets |
| Laws | The statute itself | Obeyed in more of the country each month, faster with a capable administration |
| Lasting bonuses to income, output or research from focuses, events and technology | About a sixth | Full strength after half a year |

The speeds and sizes are authored for play. They are not estimates for any country.

## Requirement status

Forty-nine requirements move from proposed to partial with this campaign, on top of P25-01, P26-01,
P26-07 and P40-01: P11-13, P17-01, P17-02, P17-04, P17-06, P18-02, P18-06, P20-01, P20-04, P20-07, P23-01, P23-04, P23-06, P23-10,
P24-01, P24-02, P24-04, P24-05, P24-06, P24-07, P24-09, P25-02, P25-06, P26-02, P26-03, P26-04, P26-08, P27-02, P27-03, P27-04, P27-06, P27-08, P29-05, P29-06, P29-07, P29-08,
P27-09, P28-01, P28-03, P28-04, P28-07, P32-01, P32-02, P32-08, P33-03, P36-02, P36-03, P36-04 and P36-05. None is complete: each
covers an abstract part of its text with authored values. P17-07 stays proposed: accounts are kept in
one constant credit, so contracts and deposits are never converted. The
[register](implementation-register.csv) remains authoritative.
