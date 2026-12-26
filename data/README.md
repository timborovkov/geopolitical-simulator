# Initial content pack: 1 January 2000

Both clients use [initial-2000-sector-production.json](initial-2000-sector-production.json) by default, with rules 31/snapshot 32. It combines the fifteen-country roster, opening facts and governing systems with explicitly authored population transitions, overlapping social memberships and infrastructure recipes. Promotion changes no data bytes or calibration. All 31 bundled packs resolve by exact saved hash without migration. The earlier integrated-government starter retains rules 28/snapshot 29; statistical history retains rules 25/snapshot 26. New manual saves use `campaign-v32.json`, while earlier campaign selections keep their separate filenames. `Content::recommended_bundled()` selects this client default; `Content::bundled()` preserves its rules-28 contract for existing callers.

The preserved `initial-2000-stable-elections.json` uses **content schema 24 / rules 24**, ID `initial-2000-stable-elections-v24`, and snapshot format 25. Country, party, policy, identity, observation and subsystem definitions are identical to rules 23. Its authored 100-seat political rule assigns remainder seats in ascending stable party-ID order, selects the largest opposition party as successor leader and resolves equal seat totals by the lowest stable ID. New successor coalitions list their members in that same ID order. Display names and definition-row order do not decide these choices. Source `authored-stable-party-order-v1` attributes this as game design, not historical electoral law. At its introduction, all 21 earlier packs retained exact-hash loading and their original behavior, bringing the bundled catalogue to 22 packs. Manual files default to `campaign-v25.json`. The offline builder reproduces this starter and its three-party fixture; `python3 scripts/build_synthetic_world.py --check` verifies their committed bytes.

The preserved `initial-2000-project-events.json` uses **content schema 23 / rules 23**, ID `initial-2000-project-events-v23`, and snapshot format 24. It preserves the preceding country, party, policy, identity, observation and subsystem definitions. Only pack metadata and the separately authored software-link source are added. Twenty earlier bundled packs retain their exact hashes, event bytes and rules; all 21 resolve by saved content hash. Manual files default to `campaign-v24.json`, leaving earlier paths separate.

The preserved `initial-2000-event-references.json` uses **content schema 22 / rules 22**, ID `initial-2000-event-references-v22`. It retains every prior country, party, policy, identity, observation and subsystem definition, adding only software event-reference metadata with separate `authored-starter-event-references-v1` provenance. Chronicle copy/find and terminal lookup expose only retained owner events. References survive filtering and save/load and never reuse expired identities; missing and foreign lookups share the same unavailable result. This grants no opening resources, powers or economic advantages. New saves use snapshot 23 and `campaign-v23.json`. All nineteen earlier packs retain exact-hash loading and their original rules.

The preserved `initial-2000-national-reserves.json` uses **content schema 21 / rules 21**, ID `initial-2000-national-reserves-v21`. It preserves every prior country, party, policy, identity, observation and subsystem definition, adding separately attributed national reserve contracts. Stocks start empty. Three days of normalized food/energy storage, 90 delivery days, a one-basis-point administration fee and a one-day AI target are authored gameplay rules, not historical stocks or storage technologies. Actual deliveries require spare import capacity after civilian physical needs; automatic releases cover post-import physical shortfalls, with food spoilage and affordability still binding. No opening cash, capacity, authority, backing or orders are granted. New saves use snapshot 22 and `campaign-v22.json`; all eighteen earlier bundled packs retain exact-hash loading. Treasury's dated last-settlement observations explain physical shortages and import bottlenecks without promising future deliveries.

The preserved `initial-2000-party-preferences.json` uses **content schema 20 / rules 20**, ID `initial-2000-party-preferences-v20`. It preserves every country, party, identity, seat, policy, observation and prior subsystem definition from the technology-eligibility roster. The only additions are attributed party fiscal positions, influence limits and pack metadata. The source `authored-starter-party-preferences-v1` labels these as scenario design, not sourced historical platforms. Explicit stable party IDs select their definitions; ideology labels do not generate positions or bonuses.

All 34 parties/governing bodies have explicit tax/service/welfare positions and importance. Thirty have authored ranges. Saudi royal, Iranian clerical, North Korean ruling-party and Myanmar military-council positions remain unknown on every axis. Iran's reformist bloc has authored scenario ranges but its religious governing route remains advisory. Nine legislative routes weight the current coalition by seats; China/Cuba use the ruling party for party-leadership pressure. Other routes retain independent backing. Sandbox opening governing platforms are aligned, with no additional cash, capacity, support or free orders. Only operating fiscal settings affect monthly backing targets; paid support, authority, consent and delivery still apply. Other preference dimensions and dated platform evolution remain unfinished.

The seventeen packs preceding party preferences retain their exact bytes and behavior; the technology-eligibility roster remains selectable. Party-preference saves use snapshot 21 and `campaign-v21.json`; exact-hash resolution retains old rules and filenames. Reference sovereignty remains unknown in this pack rather than inventing historical territory data.

The preserved `initial-2000-technology-eligibility.json` uses **content schema 18 / rules 18**, ID `initial-2000-technology-eligibility-v18`. It preserves the preceding roster and subsystems, adding separately authored programme prerequisites. Every seeded country is eligible for existing grid and agriculture programme commissioning from the 2000 bookmark, subject to ordinary backing, full funding and delivery. These dates are scenario permissions, not historical discoveries, adopted-knowledge records or completed research. Eligibility grants no cash, capacity or faster delivery. The definitions use `authored-starter-technology-eligibility-v1` provenance; full research/adoption dynamics remain unfinished.

The preserved `initial-2000-interest-accrual.json` uses **content schema 17 / rules 17**, ID `initial-2000-interest-accrual-v17`. It preserves the preceding roster and subsystems, adding separately authored fixed 4% actual/365 principal-day accrual. Fractional reporting units carry without compounding until whole interest becomes due; whole dues reconcile separately to actual cash payments and external arrears. The noncash fractional creditor claim survives principal retirement. It never funds spending. Treasury and forecasts distinguish mean rates, exact interval dues and actually paid cash. Tax, wage, purchase and price precision remain whole reporting units. This is a gameplay accounting convention, not historical debt pricing or legal settlement law.

The preserved `initial-2000-cash-management.json` uses **content schema 16 / rules 16**, ID `initial-2000-cash-management-v16`. It preserves every country, party, identity, observation, policy and loan definition from the dated-debt roster. Separately authored temporary cash retention protects only actual national cash after local/capital claims, up to 1% opening GDP for 90 days with approval -3 and a 90-day creation cooldown. Release, expiry or government change ends protection without cancelling obligations. Deferred operating payments remain arrears; matured principal remains debt. Future targets are not money, and zero collected receipts cannot fund a target. This is an authored gameplay procedure, not historical cash-management law.

The preserved `initial-2000-debt-maturities.json` uses **content schema 15 / rules 15**, ID `initial-2000-debt-maturities-v15`. It retains every country, party, identity, observation, policy and prior subsystem definition from the preserved national-fiscal roster, adding separately attributed authored 365-day principal maturities for new loans. Actual disbursement sets the date; opening calibration debt remains perpetual. Cash-backed repayment preserves local funds/reservations; unpaid matured principal stays outstanding without duplicate operating arrears. Refinancing still needs ordinary authority and finite creditor cash. The term is not a historical maturity curve, creditor-rating model or default/restructuring mechanism.

The preserved `initial-2000-fiscal-ai.json` uses content/rules 14 and retains perpetual new loans with national-funding fiscal AI. The income-band (13), fiscal (12), undertaking (11), territorial (10), expanded-observation/electoral (8), cabinet (7), commitment (6), constitutional (5), financing (4), market (3) and classic (2) packs also remain available. All twenty retain the 15-country political roster, 34 parties/governing bodies, eight opening regime configurations, four household groups per country and seven policies. Territorial models retain thirty authored budget authorities without historical regional geography claims. Both clients embed all twenty. Saves resolve by exact content hash; `--content FILE` pins a local pack and unknown hashes require their original file.

Policy and party references use distinct Rust types while retaining their existing JSON strings, including party IDs used as seat-map keys. Definition lookup and policy commands target these IDs through renames and roster reordering. No pack definitions or snapshot versions change for this typing boundary.

Rules 2/3/4/5/6/7/8/9/10/11/12/13/14/15/16/17/18/19/20/21/22 write snapshot formats 3/4/5/6/7/8/9/10/11/12/13/14/15/16/17/18/19/20/21/22/23 respectively; rules 9 is available in the fictional subnational fixture. Classic rules 2 also accept compatible format-2 snapshots. Loading retains the original rules. Version-1 packs/saves remain unsupported.

## Coverage and identity

The UK, US, France, Germany, Russia, China, India, Japan, Brazil, South Africa, Saudi Arabia, Iran, Cuba, North Korea and Myanmar are selectable. Other countries, disputed/dependent territories, subnational geography, detailed cabinets, treaties, organization memberships, military formations and technology trees are not yet represented. This is not a complete 2000 world database.

Historical country, capital, executive and party names remain a **starter identity curation, not a verified historical database**. Executive denotes the modeled governing authority, not necessarily the constitutional head of state: Jiang Zemin is general secretary, Ali Khamenei supreme leader, Vladimir Putin acting president and Kim Jong Il general secretary. Blair and Jospin are heads of government. Full dated office terms, per-office citations, national electoral laws and independent identity review remain outstanding.

The `identity-notes` source ID records these limitations. Candidate reference families include the [Wikidata office-holder model](https://www.wikidata.org/wiki/Wikidata:WikiProject_Heads_of_state_and_government/Data_Model), national government archives and election authorities in the [world-data specification](../docs/world-data-specification.md). These pointers do not claim a completed import or certification of historical terms. No restricted political dataset is bundled.

The Saudi royal governing council, Iranian clerical/reformist blocs and Myanmar governing military council are scenario governing-body representations, not assertions that they are ordinary parties or historical 100-seat legislatures. Seats, ideology labels and regular election timing are authored. Opening competitive polls are authored for day 730. In rules 8 completed polls set the next regular date four calendar years later; earlier rules retain their 1460-day recurrence; parliamentary confidence can schedule an earlier election. Future cabinets, leadership replacements and decisions are simulated outcomes, with no guarantee that actual later events occur.

## Dated population and GDP observations

The default has **29 per-observation records: 2000 population for all 15 countries and current-USD GDP for 14**. North Korean GDP is missing from the pinned mirror and retains its authored 17,000m calibration. The older packs retain six records for GBR, CHN and SAU. They come from pinned [datasets/population](https://github.com/datasets/population) and [datasets/gdp](https://github.com/datasets/gdp) mirrors. The mirrors identify World Bank population indicator `SP.POP.TOTL` and World Bank/OECD GDP indicator `NY.GDP.MKTP.CD`.

[Starter observations](starter-observations.json) records all 29 observations and the explicit missing-GDP fallback. The earlier [reference observations](reference-observations.json) remains unchanged. Each manifest retains original numeric strings, observation periods, units, applied values, transformations, source revisions, full-file SHA-256 hashes, attribution and limitations. The game embeds the same fact records and exposes them in the overview and terminal `data` inspector. Countries with these observations use `quality: mixed_observed_and_authored`; other values retain authored defaults.

**These are published mirror observations, not independently reconciled primary-source facts.** The World Bank API and national sources were not rechecked. Historical revisions can differ substantially. The Saudi population observation in this pinned mirror differs from the earlier authored seed; the source is recorded without claiming an alternative series has been validated. Annual population is a bookmark proxy, not a 1 January census. Annual GDP is truncated from current USD to million USD for the opening 2000 game calibration. No PPP conversion is applied.

Attribution: World Bank; the GDP mirror also credits OECD. GDP mirror metadata declares CC BY 4.0; population mirror metadata declares ODC PDDL. Upstream World Bank-produced data generally uses CC BY 4.0, so upstream attribution/conditions are retained rather than assuming the mirror can waive them. No restricted third-party political data is included.

Rebuild with Python's standard library:

```sh
python3 scripts/import_reference_data.py
```

For offline regeneration, pass `--population FILE --gdp FILE` using the pinned CSVs. Online and offline files must match recorded SHA-256 digests. Duplicate observations, invalid units/numbers and unexpected missing records fail; absent data never becomes zero. The known North Korean GDP gap remains explicit. The script writes only the expanded observation manifest, preserving all published packs and the earlier manifest. Add `--check` to verify extraction without writing. Run `python3 scripts/build_synthetic_world.py` afterward to assemble the expanded starter offline; earlier generated packs remain byte-identical, and validation detects stale derivations. Rust validation checks source/country references, observation units and agreement between applied facts and actual seed values. Full raw series are not bundled.

## Authored models and units

**All remaining economic values and coefficients are authored gameplay approximations**, including debt, cash, taxes, spending, capacities, group profiles, political approval, council thresholds, marker coordinates and ideology profiles. The source ID `authored-balance-v1` identifies the original calibration; new household/government definitions are original scenario content. Historical observations initialize the game; they are not causal coefficients.

Money uses millions of constant-2000 USD-equivalent game credits. Currency codes are identity metadata, not exchange-rate behavior. Annual GDP is an opening calibration, not a measured evolving national account. Population uses integer persons. Daily food/energy use modeled units per thousand persons, not empirical tonnes/GWh. Rates use integer percentage points; program capital costs use basis points of opening GDP. Positive divisions truncate; largest-remainder allocation preserves exact group totals and breaks ties by stable definition order. Small economies have visible rounding effects.

Food and energy have distinct nonnegative Rust quantity types across stocks and physical flows. Checked arithmetic rejects overflow and invalid ratios; rational scaling uses a wide intermediate and rounds down. Their JSON representation remains an integer, preserving version-2 snapshots and canonical replay results. Rates, distances and time still require further dimensional typing.

Four disjoint household classifications partition population and cash: working, public-service, transfer-dependent and asset-owning households. Population, income, savings and working-age shares are authored, not measured census or income-distribution observations. Public-service payments go to the public-service group; welfare goes 80% to transfer-dependent and 20% to working households. Private income follows authored shares. Group taxes, purchases, food delivery, employment and arrears are inspectable. Regions, age transitions, skills, complete labor markets and an endogenous price system are not yet implemented.

Living-standard indicators are read-only calculations over these disjoint group records. Income below the essential basket is financial pressure and can be offset by saved cash; actual food delivery is separate. Cash/basket days assume today's basket cost and ignore future income. The Gini is population-weighted from group-mean disposable income, rounded down to basis points; it excludes within-group inequality and is undefined for zero total income, negative disposable group income or income assigned to a zero-person group. These are authored-model outcomes, not survey poverty or inequality estimates. Before the first settlement, clients withhold realized indicators. No authoritative save state or accounting rule changes for these queries.

The external market is a separate counterpart per country, not a network between selectable states. It starts with three times opening GDP in cash, supplies up to 25% of energy needs and 35% of food needs, buys service exports worth up to 15% of realized output and lends subject to cash and debt limits. It can exhaust its funds. This is bounded trade/lending, not complete international finance.

Government definitions specify decision route, backing threshold, consent delay, council threshold and optional leadership-review interval. The UK reference uses 51 parliamentary support and 14-day consent; China uses elite/cadre backing 55/50 and 14-day consent; Saudi Arabia uses elite/council backing 50/45, immediate decrees and a council condition on large spending increases. These and their review intervals are authored institutional mechanisms, not exact constitutional reproductions. See [governing-term scope](../docs/initial-game.md) for consent, reservation, election and succession rules.

The selectable fiscal/supply crisis overrides only the selected country's policy/capacity/approval calibration; it retains the same population/GDP observations. Its scenario ID is saved and replayed. Seven programs cover income tax, services, welfare, energy, food, administration and support negotiations. Metadata specifies parameter bounds, base delays, capital costs and affected groups; Rust owns behavior. Unknown policy behavior is rejected.

## Map asset and original content

`land-110m.json` derives from [Natural Earth 1:110m land](https://github.com/nvkelso/natural-earth-vector/blob/master/geojson/ne_110m_land.geojson), downloaded 3 November 2026. Natural Earth declares its raster/vector data [public domain](https://www.naturalearthdata.com/about/terms-of-use/). Attribution: Natural Earth. The transformation retains polygon outer rings, drops holes and rounds longitude/latitude to three decimals. The client triangulates once at startup. This is geographical land display only: no sovereignty, historical border or territorial claim is asserted. Country markers are authored and do not define control.

The remaining scenario content is original authored game data. No portraits, proprietary game text or restricted political database is included. Dependency licenses are available through the crates referenced in Cargo.lock; release distribution needs the appropriate dependency notices.

`country-outlines-110m.json` contains selectable reference outlines for the 15 starter countries, compiled from Natural Earth v3.3.0, revision `aa15d45ca649047105c9fd38c5d58e95ada27fca`. The [asset manifest](country-outlines-manifest.json) pins each raw SHP/DBF/PRJ digest and URL, the compiled digest, public-domain terms, attribution, transformation and limitations. All exterior rings, islands and interior holes are preserved; coordinates are rounded to 0.001 degrees. The desktop triangulates with holes and picks geographic polygons independently of simulation state. Tests cover overseas parts, the antimeridian, omitted countries and the Lesotho hole in South Africa's outline. Marker fallback cannot select the surrounding country through that hole.

This source release is **not certified as a complete 2000 boundary layer**. It assigns the Crimea sample to Ukraine and treats Taiwan separately from CHN; these checks do not validate every disputed or historical boundary. In the simplified fallback and country overview, only the 15 roster records are drawn/selectable. Other territory there remains neutral land, and tiny islands omitted by the source scale remain accessible through search. Display geometry creates no legal sovereignty, occupation, recognition or simulation region. This fallback does not include terrain relief or date-effective historical boundaries. The current global World map and its separate reference identities are described under [Global display atlas](#global-display-atlas); administrative references and generalized lakes/rivers remain separately attributed below.

Rebuild with `python3 scripts/import_country_geometry.py`. For offline rebuilding, pass `--source-dir DIRECTORY` containing the pinned `ne_110m_admin_0_countries.shp`, `.dbf` and `.prj`; byte mismatches fail. `--validate` checks committed geometry, roster, rings and manifest checksum offline without downloading or writing. The compiler uses Python's standard library. JSON uses LF endings so checksums remain stable across platforms.

`hydrology-110m.json` contains **25 lake features and 14 river features** from the same Natural Earth v3.3.0 revision. The [hydrology manifest](hydrology-manifest.json) pins all six raw SHP/DBF/PRJ digests and URLs, the compiled digest, public-domain attribution/terms, counts, transformations and limitations. Exteriors/holes and separate river parts are retained; WGS84 coordinates are rounded to 0.001 degrees and adjacent repeated river points collapse. DBF label line-break escapes and whitespace normalize to spaces; alternate labels remain inspectable. Source-row IDs are local to the pinned release, not universal real-world IDs. Duplicate river names do not join separate features. Administrative attributes are ignored.

The map’s independent Lakes/Rivers switches and source-name hover are display controls. The physical-feature finder searches the same pinned names, alternate labels and local IDs. Case/Latin-accent matching leaves attributed display labels intact. Bounds frame the chosen feature and enable its own layer without changing country selection or the statistical overlay. Separate same-named source features remain individual results; ambiguous or empty Enter confirmation does not choose a replacement. Country selection still uses its separate outline/marker atlas; no country, region, sovereignty or resource assignment is inferred from the physical features. River stroke sizes serve readability, not discharge or channel width. This is limited generalized reference coverage, **not certified 2000 lake extents/river courses**, water-resource observations, navigability, depth, flow or a terrain-relief model. No campaign rules, saved state or historical content packs change.

Rebuild with `python3 scripts/import_hydrology.py --source-dir DIRECTORY`, containing the six pinned originals named in the manifest; omitting the directory downloads the pinned raw sources. `--check` compares exact regenerated output without writing; `--validate` checks the committed output, geometry and metadata offline. Python regression checks cover unpinned/missing source bytes, separate line parts, invalid coordinates and rings. The compiler shares the country parser’s default polygon handling and explicitly requests PolyLine type 3 for rivers.

## Fictional rules fixture

`synthetic-test.json` is an independent, entirely authored three-country pack: Aurora Republic, Boreal Union and Coral Crown. Their opening economies and household partitions are equal; decision routes, consent delays and council gates differ. All names, institutions, party bodies, statistics and marker locations are fictional test content. The real-land backdrop supplies no fictional borders or sovereignty. No historical observations or external datasets are used.

`python3 scripts/build_synthetic_world.py` produces the pack deterministically from explicit definitions. `--check` compares the committed output without writing. Both clients accept it through `--content`; the terminal also needs `--country AUR` (or BOR/COR). The recovery example accepts `--content data/synthetic-test.json` and tests the same five-year crisis objective through ordinary commands. Synthetic tests establish rule consistency; they do not establish historical accuracy or real-world calibration.

## Fictional party preferences

`synthetic-party-preferences-test.json` uses content/rules 20 and snapshot format 21. It extends the fictional sovereignty fixture, restoring Boreal's single-party/party-council route to exercise ruling-party leadership alongside Aurora's legislature and Coral's royal council. Every registered party has explicit income-tax, services and welfare positions, relative importance, source/revision and quality; `preferred: null` means unknown. Boreal's second party is unknown on every axis and Coral's second party has unknown welfare preferences. Positions and influence limits use separate `authored-party-policy-preferences-v1` attribution. No historical party preferences are claimed.

For each known axis, distance beyond the preferred interval is divided by the policy's full permitted span. Importance weights combine the three axes; unknown axes contribute no modeled pressure while reducing reported coverage. Legislative sponsors are weighted by current coalition seats; party leadership uses only the current ruling party. The weighted distance scales a separately authored maximum target reduction (0–20 points). Existing monthly drift moves held legislative or elite backing towards its adjusted target. Council support remains independent, and other governing routes have no party-preference penalty. Previews use hypothetical delivered targets; pending declarations do not change operating alignment. Ordinary authority, resources, consent, delivery, paid support and AI commands remain in force.

The preserved rules-18 roster and other earlier packs are unchanged; the default uses separately authored starter preferences. Original fixture content is required on load. Rules 20 may explicitly omit the unrelated sovereignty catalogue, leaving reference geography unknown. Wider social/institutional/regional/foreign-policy preferences, faction and leader positions, dynamic platforms and full legislative voting remain unfinished.

## Dated identities and bookmarks

Content schema 2 now accepts optional `identities` and country `governing_office` fields. The catalogue contains stable typed person/office IDs, office roles and existence intervals, office-holder terms and primary-currency intervals. Every record includes a source ID, source version and an explicit quality class: observed, reconciled, interpolated, inferred, authored or unknown. Names can change independently of IDs. Reference office roles do not grant command powers; the existing government configuration still defines playable authority.

Intervals include `valid_from` and exclude `valid_to`; a null end is open-ended. Terms cannot precede or outlast their office's existence. Overlapping incumbencies, conflicting primary currencies, missing references, duplicate IDs/sources and invalid dates fail assembly. Collective holders list explicit members; vacancy is recorded separately from an optional office with no known incumbent. A required active office must have a person, collective or explicit vacancy. This does not yet implement full appointment/succession law, personnel AI, country founding/dissolution, memberships or territorial transitions.

The loader assembles the governing name/title and currency for `Content.start`. `Content::at_bookmark` recompiles those fields for another supported date and validates the result. A campaign branches from this assembly: later reference terms and currency changes are not automatically enacted. Save content hashes prevent silently replacing a campaign's starting records. Optional fields are omitted for the original pack, preserving its rules-2 world checksum and canonical world encoding.

Civil reference dates use the Gregorian calendar, years 0001–9999. Campaign starts range from 2000-01-01 through 2095-01-01, allowing a five-calendar-year review by the existing 2100-01-01 limit. February 29 anniversaries use February 28 in a non-leap year. Ticks retain the 2000 epoch; later starts initialize fiscal execution at the bookmark through the next January boundary and offset authored election/leadership timers. Reporting and AI reviews retain their authored 30-day cadence. Annual calibration observations accept years up to the bookmark year; exact publication-date visibility and full time-series assembly remain incomplete.

`synthetic-dated-test.json`, generated by the same offline script, starts on 2001-07-15. Aurora has a head of government, collective head of state, vacant speaker and unknown auditor. An intentionally one-day reference term tests exact handover boundaries; it is entirely fictional. The fixture also supplies a future primary-currency identity. Neither reference change forces a running campaign. No dates or people in this fixture are historical claims, and the original 15 countries have not received invented office-term histories.

## Relative-price rules and fixtures

`synthetic-market-test.json` is an authored, reproducibly generated three-government fixture using content schema 3 and explicit rules 3. Earlier packs omit `rules`, default to rules 2 and retain their canonical content/world encodings. A rules-3 pack requires market definitions; rules 2 reject them. This prevents older clients from silently treating the new fixture as a fixed-price game. The original classic pack remains unchanged. The preserved 15-country market variant uses the same country/policy/fact definitions, with market assumptions attributed separately to `authored-markets-v1`.

Stable typed good IDs identify food and energy definitions independently of names. Units, price bounds, maximum daily relative adjustment, import caps, storage ceilings, food spoilage and the food share of essential baskets are content-defined and source-tagged as authored. Energy storage loss is explicitly zero in this version; network losses require a later model. Food and energy remain distinct quantity types. A relative price of 1.00 is the opening index, not an observed currency price or CPI.

Settlement uses yesterday's announced index. Food reprices the configured part of household baskets, and both prices scale bounded import bills. Supply versus affordable demand determines the following day's index, with capped proportional adjustments and downward integer rounding. Physical need, requested use and delivered consumption remain distinct. Food requests reflect household affordability; energy requests are physical industrial need, with cash settlement modeled for imports only. Price changes neither create money nor rewrite earlier transactions. The record reconciles opening stock plus production/imports to delivered use, explicit loss and closing stock. Existing supply, fiscal, consent, political and AI phases remain ordered; full sector recipes, wage-setting, general inflation and banking remain absent.

Rules-3 snapshots require format 4; rules-2 snapshots continue to write format 3. Supported older snapshots resolve to the classic bundled data when no explicit pack is pinned and retain their original files until explicitly saved/restored. A converted recovery backup is uniquely archived before later backup rotation can overwrite it. Save conversion archives originals by their format number; incompatible rules or content are rejected rather than repricing an old campaign. Autosave and default manual filenames distinguish formats.

## Financing, constitutional and commitment fixtures

`synthetic-finance-test.json` (rules/content 4) adds authored borrowing routes, consent delays and emergency costs. `synthetic-constitution-test.json` (rules/content 5) adds eight authored governing templates, lawful/contested transitions and fictional AI preferences. The rules-5/6/7 starters use the same transition definitions with separately attributed provenance and preferences for each opening regime. These are gameplay assumptions, not historical constitutional or debt-market facts.

`synthetic-commitment-test.json` (rules/content 6, snapshot format 7) adds authored amendment administration costs, per-proposal amendment limits and observed-review intervals. The fixture retains its fictional country/party names and data; the rules-6/7 starters use the same procedures with separate authored provenance. Paid amendments, withdrawal with sunk costs and programme history are simulated outcomes derived from ordinary commands. Outcome reviews do not turn observed before/after differences into historical facts or causal estimates. All fixtures are rebuilt offline by `build_synthetic_world.py` and validated with `--check`; source versions and exact content hashes distinguish each model.

`synthetic-cabinet-test.json` (rules/content 7, snapshot format 8) adds nine authored portfolios across the three fictional countries and two generated candidate profiles per portfolio. Candidate IDs use the generated namespace; skill and political acceptability are game parameters. Unassigned portfolios use permanent civil service; this initial state asserts no historical vacancies. Explicit appointment/dismissal costs and jurisdiction mappings affect only new preparation. The default uses the same model with 45 authored functional portfolios and 90 generated nominees, separately attributed to `authored-cabinet-v1`. Published earlier packs remain unchanged.

`synthetic-election-test.json` (rules/content 8, snapshot format 9) adds authored independent electoral mandates, review/campaign intervals, administration costs and calendar-year regular terms. Boreal intentionally starts presidential here, with legislative policy authority but no government power to request an early poll; this differs from the preserved earlier party-government fixtures. Aurora remains parliamentary and Coral royal. All names, procedure parameters, opening poll schedules and generated officials are fictional. Recorded polls are simulated outcomes, not historical records or electoral-integrity certification. The preserved rules-8 starter uses the same procedures across 15 countries with separate `authored-elections-v1` provenance; early-poll requests are configured for parliamentary and semi-presidential forms. Opening country/party/office data remain identical to the preserved rules-7 pack. These powers and procedures are game assumptions, not sourced national election law.

`synthetic-subnational-test.json` (rules/content 9, snapshot format 10) adds two authored, disjoint budget jurisdictions per fictional country. Aurora combines autonomous provincial services with delegated municipal services; Boreal has a federal charter with both autonomous; Coral has delegated unitary administration. Population shares sum to the country and do not represent overlapping administrative tiers or real borders. Fixed tax entitlements allocate a rounded collected-tax pool to protected public subaccounts. Base purchases use available local cash and create no unpaid work; accepted supplements pre-fund their entire fixed term. Consolidated cash/accounting includes local payments, while national availability and the funding outlook exclude local entitlements/escrow. Frozen budget forecasts project current purchasing rates; finite grant end dates remain explicit in term records. No historical local officials, tax rates, regional household statistics, charter reforms, contested seizures, staffing or service-quality data is asserted. The preserved rules-8 roster retains its original behavior.

## Authored territorial government

`initial-2000-territorial.json` adds two disjoint budget jurisdictions per country, with population weights 60%/40% and opening local purchasing level 2. These are budget partitions, not historical regions or geography. The authored opening model uses federal templates for USA, BRA, DEU, IND and RUS, decentralized templates for the other competitive governing forms, and delegated templates for the remaining starts. Federal/decentralized/delegated models allocate 30%/20%/10% of collected income tax, apportioned by those population weights. These shares, services and autonomy are gameplay calibration, not observed regional fiscal facts or a reconstruction of national law. AI targets the opening templates.

Local grants and delegated service orders use the preserved rules-9 mechanics; lawful/contested charter reforms, local compensation and explicit contested base-fund requisition use the rules-10 fixture's procedures with separate `authored-territorial-government-v1` provenance. Existing local cash and accepted grants survive charter changes. No local tax-rate setting, regional households, elections or coercive forces are claimed. The offline builder preserves every earlier published pack byte-for-byte.

## Fictional delivery undertakings

`synthetic-undertakings-test.json` uses rules/content 11 and snapshot format 12. Its three authored templates demonstrate an energy-delivery public pledge, governing support conditional on a higher service level, and a fixed deadline attached to a pending owned policy commitment. Source-tagged procedures specify review, political effects, administration, deadlines and per-kind intervals. Shared policy milestones and actual delivery evidence determine outcomes; declaring an undertaking neither orders the policy nor supplies its resources. Credibility derives only from recorded fulfilment, breach, accepted withdrawal and accepted supersession; it gates new undertakings and is not a general capacity multiplier. The governing-support arrangement does not claim cabinet coalition formation, and public delivery pledges are not a complete electoral campaign model. Commercial contracts and treaties remain outside this fixture. Every earlier pack, including the preserved territorial rules-10 roster, remains unchanged.

## Preserved delivery undertakings

`initial-2000-undertakings.json` derives offline from the preserved territorial roster. Three templates use separate `authored-delivery-undertakings-v1` provenance: an energy-capacity public pledge, governing support conditional on a higher public-service budget, and a deadline attached to an existing owned policy project. The first two retain the fixture's procedures; the linked-project delivery window is 365 days to accommodate longer administration programmes across the seeded roster. Goals depend on the current operating setting and remain subject to policy limits, authority, consent and resources. No historical campaign promises, party agreements or cabinet coalition formation is claimed. Earlier data files and their exact content hashes remain preserved.

## Fictional annual and supplementary fiscal plans

`synthetic-fiscal-plans-test.json` uses rules/content 12 and snapshot format 13. Separately versioned authored procedures combine current-year supplementary or next-year annual changes to income tax, public services and welfare. A 14-day minimum review also honors any longer institutional consent delay. Administration costs 3 basis points of opening GDP; all included policy implementation costs remain reserved until the whole package is approved or refused. Preparation has a 30-day interval; next-year proposals open in the final 180 days. Enactment funds real policy commitments; annual delivery is floored at January and can remain later if preparation requires it. Recurring spending is subject to daily cash execution. Reviews must fit the selected fiscal year. Rules-12 closes the previous year before January transactions; initial opening has no flow, while later years include January 1. These are fiscal setting plans, not historical budget laws or hard appropriation ceilings. Pending sponsorship and decision-date backing apply. Earlier packs, including the preserved rules-11 starter, remain unchanged.

## Preserved fiscal-plan roster

`initial-2000-fiscal-plans.json` derives offline from the preserved undertaking roster. Every country, party, policy, identity, observation and prior subsystem definition is retained. Fiscal procedures use separate `authored-fiscal-plans-v1` / `starter-fiscal-plans-v1` provenance. Country-specific authority still applies through each governing form; under-backed governments must first negotiate ordinary support. Full implementation reservations protect local claims and other commitments. The initial opening has no daily flow; later fiscal years include January 1 after closing the previous year. Hard appropriations, detailed tax bases and historical budget-law calibration remain unfinished. Earlier packs retain their original content and fiscal timing.

## Fictional progressive private-income bands

`synthetic-income-bands-test.json` uses rules/content 13 and snapshot format 14. Its explicitly authored `income_taxes` definition has stable band IDs, 365-day annualisation, GDP-per-resident thresholds and marginal-rate multipliers. The illustrative lower bounds are 0%, 10%, 75% and 150% of opening GDP per resident; factors are 0, 1, 1.5 and 2 times the existing standard income-tax setting. This is a representative-resident calculation within each disjoint cohort, not an intra-cohort distribution, legal filing system or historical tax schedule. Annualised aggregate private income is split across marginal slices before collection capacity is applied. Capacity is applied to the unrounded numerator before daily withholding is rounded per cohort in whole million-credit units. Only private income actually received is withheld; public/local service payments and welfare are excluded from this base. Potential withholding is not a receivable or cash balance. The last settled private report reconciles cohort gross to private wages, paid tax to household withholding/revenue, and local claims to collected receipts. Opening snapshots have no realized report. Same-day later developer edits do not rewrite the settled standard rate or administration. Existing tax-policy and fiscal-plan delivery control the standard reference rate; individual bands are fixed by this scenario. Other tax bases, enforcement law and historical calibration remain unfinished. The current starter and preserved rules-13 roster use the same band model with separate authored provenance; preserved rules 12 and all earlier packs retain their original definitions and behavior.

## Preserved income-band roster

`initial-2000-income-bands.json` derives offline from the preserved fiscal roster and adds `authored-private-income-bands-v1` / `starter-private-income-bands-v1` provenance. All country, party, identity, 29 observation and prior subsystem records remain unchanged. Only the income-tax policy name and description change to explain the standard marginal reference rate. Bands, private-base exclusions, rounding and actual collection use the same model as the fictional fixture. Format-14 campaigns have a separate manual path; format-13 fiscal campaigns retain their original behavior and resolve by exact hash. This does not add historical national tax schedules, within-cohort distributions, other tax bases or hard appropriations.

## National fiscal-review objective

`synthetic-national-fiscal-ai-test.json` and preserved `initial-2000-fiscal-ai.json` use rules/content 14 and snapshot format 15. The fiscal AI tests the national unchanged-policy balance after protected local claims, rather than the consolidated balance used in earlier rules. A positive consolidated balance can still require a national adjustment. The existing budget command remains responsible for authority, available cash, fees, cooldown, reservations, review and delayed operation; overlapping fiscal programmes prevent duplicate packages. This changes the decision objective, not the tax, country or institutional definitions. Default provenance is `authored-national-fiscal-ai-v1`; no historical government decisions, privileged receipts or optimal planning are claimed. The preserved income-band roster retains its original rules-13 AI behavior and exact hash. All thirteen earlier packs remain available alongside the new dated-debt starter.

## Optional dated loan principal

`synthetic-debt-maturities-test.json` adds authored rules/content 15 with snapshot format 16 to the fictional national-fiscal fixture. New loans mature 180 days after actual disbursement; opening calibration debt remains perpetual. Cash-backed scheduled repayment, protected reservations/local claims, overdue principal, explicit refinancing and bounded AI anticipation use shared accounting/authority rules. The term and payment priority are original scenario assumptions, not historical calibration. The fixture is reproducibly generated by `scripts/build_synthetic_world.py`; it is not a bundled historical roster and must be supplied explicitly to load its saves.


## Temporary national cash retention

`synthetic-cash-management-test.json` isolates rules/content 16 and snapshot format 17 across three fictional governments, retaining its original 180-day new-loan terms. `initial-2000-cash-management.json` applies the same bounded procedure across the preserved 15-country roster with separate `authored-starter-cash-retention-v1` provenance and unchanged 365-day new-loan terms. The all-country exhaustion check funds normal decisions only from actual receipts; the existing whole-million accounting gives Myanmar zero opening tax receipts in that state, leaving its target unfunded. Finer monetary precision remains future work. Every older pack retains its definitions and exact-hash resolution.

## Carried debt interest

`synthetic-interest-accrual-test.json` isolates the same rules-17 convention with three fictional governments and its retained 180-day new-loan terms. The default pack retains 365-day terms and uses separate `authored-starter-interest-carry-v1` provenance. All previous country, party, observation, policy, tax, local-government and cash-management definitions remain unchanged. Earlier bundled packs retain their exact definitions and hashes. Fictional fixtures still require their original explicit file on loading.

## Dated technology eligibility

`synthetic-technology-eligibility-test.json` isolates content/rules 18 and snapshot format 19. Its typed technology definitions, earliest commissioning dates, eligible-country lists and policy prerequisites are attributed to `authored-technology-eligibility-v1`. Grid planning becomes eligible on 2000-01-31; agronomic planning is already eligible at the bookmark. These fictional dates are authored restrictions, not historical discoveries, adoption records or innovation forecasts. All prerequisites must pass before ordinary policy or fiscal-package commissioning. Passing the date creates no cash, capacity, researched/adopted knowledge or shortened construction. The default uses the same checks with baseline eligibility from its 2000 bookmark and separate authored provenance. All sixteen earlier packs retain their definitions; this fixture still requires its original explicit file on loading.


## Fictional sovereignty and recognition references

`synthetic-sovereignty-test.json` uses content/rules 19 and snapshot format 20. Five typed territories have independently attributed legal claims and control records. The fictional Strait Islands have Aurora sovereignty recorded with Boreal occupation at the 2000 bookmark; the 2001 bookmark instead records disputed Aurora/Boreal claims and Coral civil administration. A fifth territory explicitly records unknown sovereignty/control. These are original fictional records, not historical or legal assertions. There is no geometry link, territorial revenue, military force, combat or occupation administration mechanic.

Recognition is directional and independent: Coral recognizes Aurora, Boreal initially does not, and reverse/unlisted pairs are unknown. Exclusive validity intervals prevent simultaneous conflicting records for a territory or recognition pair; registered territories need an explicit record, including unknown status, at the chosen bookmark. Every record retains source/revision/quality. Future reference records initialize later bookmarks and never force campaign events; live government and regime changes do not rewrite them. The public inspector labels its bookmark and keeps private accounts separate. The preserved rules-18 roster and earlier packs retain exact definitions/behavior; the current starter leaves reference sovereignty unknown. This optional fixture requires its exact original pack for loading. Full historical sovereignty, territorial changes, recognition diplomacy and occupation simulation remain unfinished.


## Fictional national reserves

`synthetic-national-reserves-test.json` extends the fictional party-preference fixture with content/rules 21 and snapshot 22. The source `authored-national-reserve-contracts-v1` defines three days of storage per commodity, 90 delivery days, administration at one basis point of opening GDP and a one-day AI order target. National stocks start empty. Units are the existing typed food/energy equivalents, not historical reserves, tonnes, MWh, fuel deposits or electricity-storage technologies. All nineteen preserved bundled packs retain their definitions and rules.

Orders pay administration immediately and reserve their full quoted purchase cost. Prices are fixed to the next-settlement index at proposal. Consent rechecks ordinary backing and pending cabinet sponsorship; accepted commitments survive subsequent cabinet changes. Delivery begins no earlier than the next settlement, uses spare commodity import capacity after civilian physical need is covered, and ends after the specified number of delivery days. The cumulative fraction of the quoted cost is rounded up before goods are delivered; later increments may use an already prepaid fraction, and the completed contract pays exactly its quote. Procurement is recorded as actual national payments; administration is a one-off capital/programme charge. Local funds, cash retention and other reservations remain protected. Fixed-price contracts are an explicit scenario convention, not an imported commodity exchange or credit market.

After normal imports, national stocks fill remaining physical shortfalls. Releases enter the civilian supply identity separately from production and civilian imports. Existing household affordability still controls food delivery. National food stocks lose the same whole-unit storage fraction as civilian food; energy has the existing zero-loss convention. Owner records reconcile opening stocks plus purchases minus releases and losses to closing inventory, and lifetime stock totals reconcile independently. Quota checks include civilian and national imports. Pending/active cancellation releases only unspent purchase reservations; goods and administration remain paid, and active cancellation needs ordinary authority. Unfilled contracts expire, with no new arrears for quantities never purchased. Order history retains 128 records; cumulative inventory flows remain. Private stocks, quotes, reservations and order IDs remain outside foreign reports.


## Fictional stable event references

`synthetic-event-references-test.json` extends the fictional national-reserve pack with content/rules 22 and snapshot format 23. The only definition changes are pack metadata and the authored technical source `authored-event-reference-contract-v1`. Country-scoped counters assign typed references such as `AUR#12`; counter state and retained references persist independently of vector positions. They identify software records, not historical observations or new resources. New-pack country IDs are bounded to 128 UTF-8 bytes without whitespace/control characters so every printed reference can be entered in both clients. Existing packs retain their original ID rules.

The existing global 400-entry event window remains; expired references are not reused or presented as known records. Owner projections contain only that government's retained events, and observer projections contain none. Lookup publishes no other country's event records or sequence state. New-rule commands and individual daily steps preserve their prior state if event allocation or reference validation fails; completed earlier days remain completed. Normal AI/player outcomes are unchanged apart from reference metadata. The default roster uses the same event-reference mechanism with separate starter provenance. All nineteen preceding bundled packs retain their definitions and behavior, and the fictional fixture requires its exact original file on load.


## Linked programme event records

`synthetic-project-events-test.json` extends the fictional stable-reference fixture with content/rules 23 and snapshot 24. `initial-2000-project-events.json` applies the same technical convention across the preserved 15-country roster. Sources `authored-project-event-contract-v1` and `authored-starter-project-events-v1` describe software behavior, not historical observations or new policy powers.

Every new-format event has a typed context. General notices have no programme link. Policy proposals, paid amendments, consent/refusal, operating delivery, withdrawal and observed reviews refer to their owned `CommitmentId` and recorded stage. Validation reconciles each link with the same country's lifecycle record and event date; it rejects missing contexts, unknown/foreign references, unsupported stages and inconsistent dates. Earlier formats have no context field and retain their original replay behavior. Display names, translated text and filtered row positions never select a record.

Owner-only event lookup can resolve a linked programme's current pending or historical state. Observer and foreign-event lookup yield no private record. The existing 400-event window still expires event references without deleting programme history or reusing IDs. Inspection spends nothing and grants no operating effect, consent exemption or foreign information. Observed outcome reviews remain subject to other policies, prices and shocks; the link establishes recorded programme identity, not an isolated causal estimate.

### Stable political selection fixture

`synthetic-stable-elections-test.json` supplies the rules-24/snapshot-25 fictional scenario. Aurora's opening three parties hold 60/20/20 seats; the added third party has explicit unknown fiscal positions. The existing policy, resource, legal and financing constraints remain active. All six party-row permutations produce the same 15/43/42 result and successor in the unreformed authored crisis. A separately journaled developer control exercises an equal-seat 16/42/42 poll. [Political ordering tests](../crates/sim-core/tests/stable_elections.rs) retain exact classic/rules-23 counterexample hashes; [starter/recovery tests](../crates/sim-core/tests/stable_elections_starter.rs) protect all 22 pack resolutions, unchanged definitions and mixed-format recovery. Reproducing an older custom fixture still requires its exact original file.


## Administrative reference geometry

[administrative-references-10m.json](administrative-references-10m.json) contains 726 pinned Natural Earth v3.3.0 admin-1 source features for the fifteen starter country IDs. [The manifest](administrative-references-manifest.json) attributes all four binary inputs, SHA-256 digests, UTF-8 encoding, revision, license, transformation and compiled checksum. The compiler preserves `ADM1_CODE` keys, original names/aliases, separate polygon parts and holes, rounding WGS84 coordinates to 0.001 degrees. Eight records have neither a source name nor a type and remain explicitly unnamed reference areas; they are not assigned invented labels or powers.

[playable/](playable/) holds the first-level divisions of the countries that became playable later: 110 for Italy, 81 for Turkey, 8 for Pakistan, 16 for Poland, 27 for Ukraine (Crimea and Sevastopol among them), 29 for Finland, 17 for South Korea, 13 for Canada and 27 for Egypt. They come from Natural Earth v5.1.1, a newer release than the one above, with the same rounding. Each file carries its own source record and checksum; `scripts/import_added_geometry.py` writes and `--validate` checks them. See [playable countries](../docs/playable-countries.md).

Rebuild with `python3 scripts/import_administrative_geometry.py`; add `--source-dir PATH` to use original SHP/DBF/PRJ/CPG files offline. `--validate` checks the committed bytes, provenance, coverage and rings without downloading or writing. Source encoding support preserves the existing Latin-1 default used by the older country/hydrology imports. The administrative asset does not alter content-pack hashes, governing regions, sovereignty, control, public statistics or campaign saves. Administrative coverage is a geographic reference from this release, not a certified 2000 jurisdiction map. Dataset resolution differs from the existing 1:110m land/country outlines.

`provinces.json` groups all 726 of these divisions into the 205 provinces of the grand-strategy game. The grouping, shares, infrastructure, mood and specialities are authored for play, not statistics; see [Provinces](../docs/provinces.md).

## Optional opening identity crosswalk

[initial-2000-bookmark-identities.json](initial-2000-bookmark-identities.json) is reproducibly derived from the preserved rules-24 starter by `build_bookmark_identity_starter` in [the offline builder](../scripts/build_synthetic_world.py). It retains every prior policy, institution, household, balance, party label and source record. The added source explicitly classifies its reference IDs, office roles and one-day coverage as authored metadata derived from existing labels; it is not new historical tenure research. People retain the earlier identity-notes limitations. Stable IDs use country/party references, with an explicit shared-person crosswalk independent of label lookup. The compiler rejects label disagreement on those declared shared identities.

There are 37 named person references, 49 governing/party offices with explicit terms and 15 primary-currency records. France's governing executive and party leader remain different people; the German Greens' collective leadership preserves an empty, unknown membership list rather than creating a person. Each office/currency interval covers 2000-01-01 through exclusive 2000-01-02. These are coverage bounds, not historical accession, departure, office founding or currency-transition dates. Absent additional offices remain unknown. Later bookmarks fail coverage validation rather than extrapolating an incumbent. Ongoing campaigns never schedule a reference-driven handover. Live generated successors still need a broader actor-identity system; this pack does not close P01-02/P02.

The pack is optional, retains rules 24/snapshot 25 and has its own manual filename. It is the 23rd bundled pack; every previous file remains byte-identical. Run `python3 scripts/build_synthetic_world.py --check` to verify reproducibility.


## Optional authored statutory authority

[initial-2000-statutory-authority.json](initial-2000-statutory-authority.json) copies the unchanged rules-25 starter roster, parties and preceding subsystem definitions, then adds an explicitly authored law workflow under content/rules 26 and snapshot format 27. It was the 25th bundled pack; at its introduction the default remained rules 25. [synthetic-legislation-test.json](synthetic-legislation-test.json) supplies the same rule for the three-government test world. Neither file claims historical national legal accuracy.

The High-service appropriation authority is available for proposals from 2000-01-01 in every scenario country. New service targets of at least 14% opening GDP require enacted permission, including amendments and changed fiscal targets; existing operating services are retained. Drafting/implementation costs total two basis points of opening annual GDP, rounded down to at least 1m; drafting pays 25% of that whole cost, rounded down to at least 1m, and the remainder is protected actual cash. Existing country-specific governing consent precedes seven implementation days; the proposal cooldown is thirty days. Configured AI targets use the same paid procedure. Enactment supplies no services, output or cash, and subsequent programmes retain their normal funding and delivery requirements.

[The offline statutory builder](../scripts/build_statutory_world.py) copies the preserved historical/fictional inputs and records each input SHA-256 in the added source attribution. Run `python3 scripts/build_statutory_world.py --check` to reproduce both committed outputs without writing them. All 58 preceding JSON data files retain their hashes. The normal campaign catalogue and exact-hash save loader include the new optional starter; earlier campaigns retain their own formats and behavior.

## Optional live executive identities

[initial-2000-executive-identities.json](initial-2000-executive-identities.json) is the 26th bundled pack: content/rules 27, snapshot 28. It preserves every historical country definition, party, reference person, office, observation and economic calibration from the preceding statutory pack. All 15 opening executives resolve to existing person/office keys. Its additional source describes authored continuity rules, with no additional historical incumbency dates or invented collective members.

[synthetic-executive-identities-test.json](synthetic-executive-identities-test.json) explicitly authors a person, an unknown incumbent and a collective for the three-country fixture. Empty collective membership means unspecified. The separate vacancy test uses an explicit vacant reference; absence of a source term is unknown rather than vacancy.

[The offline executive builder](../scripts/build_executive_identity_world.py) records the preserved input SHA-256 and reproduces both outputs with `python3 scripts/build_executive_identity_world.py --check`. The live holder resolves through a person or governing-body key rather than a display name. Generated cabinets, leadership councils and transitional authorities receive country-scoped monotonic body keys distinct from governmental mandates. Opening offices remain reference bookmarks; current powers follow existing governing rules. Later source terms never force an appointment in an ongoing campaign. Broader person careers, office succession, agreements and assets remain unfinished under P01-02/P02.


## Public auxiliary industry investment exercise

[initial-2000-industry-investment.json](initial-2000-industry-investment.json) and [synthetic-industry-investment-test.json](synthetic-industry-investment-test.json) preserve their rules-31 source inputs and add attributed public equipment programmes under rules/content 32 (save 33). The [offline builder](../scripts/build_industry_investment_world.py) pins the complete preceding input SHA-256 and labels capacities, costs, maintenance and procedural periods as authored design. It does not claim historical sector assets, ownership, national investment or returns. The catalogue now includes 31 packs; both clients continue recommending the existing production pack (31/32), and older campaigns resolve exact saved hashes.

Each sector receives one policy and a positive country-specific increment, derived from its opening installed batches with a minimum of one. Each paid operation adds one level up to three. A 100-basis-point opening-GDP capital cost, 90-day construction period and 20 country package units accompany ordinary administrative preparation, governing consent, reservation and payment. Actual stored packages are consumed in stable commitment order after settlement. Levels derive installed batches and corresponding recipe equipment; no duplicated asset counter, extra jobs, wages or GDP is introduced. New assets first produce the following day. The last settled physical maintenance readiness limits additions while the opening equipment convention stays preserved.

Each level owes 10 basis points of opening annual GDP per 365 days, with an exact denominator-bearing fractional calculation. Whole dues transfer Treasury cash to Firms through the existing maintenance/arrears settlement; fractional claims are not spendable money. Each installed level also needs one country-specific maintenance input unit daily. Frozen forecasts retain their GDP/rate/levels/carry assumptions and sum interval upkeep before rounding; they do not multiply a rounded daily installment. Operating history independently reconstructs asset levels, changes, eligible production days and cumulative fractional claims. Private product markets, endogenous labor, investment profitability, depreciation and closures remain unfinished.


## Current default campaign

New campaigns in both clients select the existing [integrated business-finance pack](initial-2000-business-finance.json), rules/content 38 and snapshot 39. This promotion changes no JSON, source attribution, country, party, observation or financial assumption. The [former default production pack](initial-2000-sector-production.json) remains selectable under **New campaign → Other campaign systems → Earlier · population & production**. Every earlier save resolves its exact original content. Earlier sections record the provenance and default status at each pack's introduction; the current recommendation combines their delivered systems and remains an incomplete initial game.


## Private productive equipment variant

The [private investment roster](initial-2000-private-investment.json) and [fictional exercise](synthetic-private-investment-test.json) use rules/content 39 and snapshot 40. The [offline generator](../scripts/build_private_investment_world.py) preserves all 84 predecessor JSON files and adds explicit corporate equipment assumptions, including zero opening private equipment. Each cash-paid external lot is a private productive asset distinct from public auxiliary goods; the authored supplier can deliver at most one lot per country at each 30-day review. Installation, capacity contribution, paid-factor readiness, lifetime, depreciation, payback and active-lot limits are defined in content. No historical ownership conversion, extra payroll, residents, jobs or GDP is claimed. The former business-finance pack remains the current default and the exact-hash catalogue now contains 38 bundles.


The optional [private payroll campaign](initial-2000-private-payroll.json) and [fictional exercise](synthetic-private-payroll-test.json) add rules/content 40 and snapshot 41. Run `python3 scripts/build_private_payroll_world.py --check` to verify the attributed offline generator. Its parent equipment packs and all 86 preceding JSON files remain unchanged. Private employment shares and wage bills are authored, with stable country/cohort contracts and explicit unpaid claims. Public service employment remains a funding estimate. These definitions do not claim historical employment coverage, individual contracts, recruitment or formal insolvency. The exact-hash catalogue contains 39 bundled packs, and the recommended default remains finance rules 38.

## Grand-strategy campaign

[initial-2000-grand-strategy.json](initial-2000-grand-strategy.json) (content/rules 42, snapshot 43) extends the business-finance starter with 15 strategic powers, 159 smaller states in 12 regions, opening relations, agendas and decision events. Run `python3 scripts/build_grand_strategy_world.py --check` to verify it. All added numbers are authored gameplay values, not observations. Dated events use well-known occasions as prompts only.

The desktop bundles country flags from flag-icons and Phosphor icons (both MIT), and the Archivo font (SIL Open Font License). Licence texts sit beside them in `crates/desktop/assets`. `scripts/draw_flags_of_2000.py` redraws the flags of DR Congo, the Comoros, Lesotho and Iraq as they were on 1 January 2000.

### Constitutions, political culture and state capacity

[constitutions-2000.json](constitutions-2000.json) holds the constitution in force on 1 January 2000 for the 24 full countries and 31 of the largest further ones, and opening values of political culture and state capacity for 179 countries. For the other 119 countries `plain` lists facts by article with their source: death penalty, chambers, regions, official religion, choice of the head of state, length and number of terms. The weight of religion is judged for 196 countries. `python3 scripts/build_constitution_data.py` writes the file, and `--check` compares it with the script.

**Articles** follow the constitutions and basic laws named for each country. The [comparison with the texts](../docs/constitution-sources.md) lists what was checked.

**Culture and capacity are authored game values.** The habit of elections, the habit of free speech, the weight of religion, the reach of the state, the strength of courts and the honesty of offices are judged in five steps from 1 to 5. Every step gives a reason in one sentence, for one country or for a group. The judgements come from general knowledge of the countries. They follow no index, and no figures of an index are stored. Attachment to a crown, self-rule of regions and obedience to authority are estimates as well.

Limits:

- A step is a judgement for the game and not a measurement. Other people would place some countries one step higher or lower.
- Each article reduces a long text to one of a few values. Where practice and text differ, the note of the country says which one was entered.
- The weight of religion says how far religion shapes public life. The shares of believers in [peoples-2000.json](peoples-2000.json) only say who belongs to a faith, so they are not used as this value. The script checks that religion never weighs more than the share of believers.
- Culture describes what a population has lived with. It is never derived from ethnicity.

## People in 2000

Two files describe the people that a campaign opens with. The game joins them with its own list of
provinces; [the design of the population system](../docs/population-design.md) explains how.

[population-2000.json](population-2000.json) holds one row for each of 234 countries and territories: people and
their ages, births and deaths by age, town dwellers, work, schooling, income, foreign-born people and remittances. Stocks
are those of 1 January 2000 and flows those of 1999, or the nearest earlier or later year with an observation.

| Source | Release | Licence | Used for |
|---|---|---|---|
| United Nations, World Population Prospects | 2024 | CC BY 3.0 IGO | People by age, births, deaths, net migration, life expectancy |
| World Bank, World Development Indicators | read on 25 December 2026 | CC BY 4.0 | Town dwellers, work, schooling, foreign-born people, remittances, income a head |
| Natural Earth, through the bundled map | commit named below | public domain | Middle of the settled land, neighbours on land |

Rebuild it with `python3 scripts/build_population_data.py --source-dir FOLDER`; `--check` compares instead of writing. The
script pins the four United Nations files by SHA-256 and downloads what the folder lacks. The World Bank interface serves
only its current revision, so those figures can change between two downloads. The script merges Serbia with Montenegro and
Kosovo, and Sudan with South Sudan, as they were one country each. The field `guess` names every figure that is missing at
the source and was filled in, by a simple rule from life expectancy or by hand. Taiwan's figures outside the United Nations tables are hand-made.
The published rates are later reconstructions; a statistics office of the time did not know them so exactly.

[peoples-2000.json](peoples-2000.json) lists the peoples and faiths of 194 countries. Shares marked `factbook` follow *The World
Factbook 2000* of the US Central Intelligence Agency, a work in the public domain, read from the
[Project Gutenberg text](https://www.gutenberg.org/ebooks/3672) (SHA-256 `97693aeae69173a73c349c9c0a956a45ef1a74ab3ecd9d7fb07d685601665db1`).
They are rounded, often rest on censuses of the 1980s and 1990s, and some broad groups were split by hand. The 71 countries
marked `estimate` were set by hand, because that text has no entry, gives no shares, or gives a count that events before 2000 had
overtaken, as in Bosnia, Croatia and Kazakhstan. Homelands, leaning to town or village, foreign citizens, people without papers,
refugees are hand-made estimates for play, not published statistics. Small neighbouring peoples are
grouped. Names and groupings imply no judgement on any claim, and the table has no mark for people whom a state refuses citizenship.

The part `provinces` gives the peoples of single provinces in thousandths, and
[build_province_peoples.py](../scripts/build_province_peoples.py) writes most of it (`--check` compares). Census tables, added up
over the divisions of a province:

| Country | Table | Limits |
|---|---|---|
| United States | [Census 2000 PHC-T-6](https://www.census.gov/data/tables/2000/dec/phc-t-06.html), read through the [Iowa Data Center](https://www.iowadatacenter.org/datatables/UnitedStates/usstracehispanic2000.pdf), and [PHC-T-10](https://www.census.gov/data/tables/2000/dec/phc-t-10.html) | Asian Americans split by hand; Japanese Americans are missing |
| Brazil | [IBGE, Censo 2000, table 2094](https://sidra.ibge.gov.br/tabela/2094) | Colour or race as people named it |
| Russia | [Census of 2002 by region](http://www.demoscope.ru/weekly/ssp/rus_nac_02.php) | Small peoples joined with neighbours; peoples without an own entry left out |
| South Africa | [Census 2001, Census in Brief](https://www.statssa.gov.za/census/census_2001/census_in_brief/CIB2001.pdf) | Home language and population group combined |
| Ukraine | [Census of 2001 by region](http://2001.ukrcensus.gov.ua/eng/results/general/nationality/) | Kyiv city, Zaporizhzhia, Poltava, Khmelnytskyi and Ivano-Frankivsk entered from memory of the same census, not checked against its pages |
| Pakistan | [Census of 1998, language usually spoken](https://www.pbs.gov.pk/sites/default/files/other/yearbooks/yearbook2010/Population/16-20.pdf) | "Others" shared out by hand; Kashmir, the northern and the tribal areas are estimates |
| China | [Statistical Yearbook 2001, table 4-11](https://www.stats.gov.cn/english/Statisticaldata/yearlydata/YB2001e/htm/D0411e.htm) | Only Han against all minorities; the split among the minorities is an estimate |

Provinces of Britain, India, Canada, Poland, Iran, Turkey, Germany, Saudi Arabia, France and all others in the list are estimates set
by hand. For the first four they were set to agree with the census of 2001 or 2002 as remembered, without its tables at hand. Iran and
Turkey publish no such count: estimates for the province of Tehran put Azerbaijanis between a fifth and a third, and one for Istanbul
in 1990 put Kurds at 8 percent. Countries that the game holds as one province have only their national shares.

[province-ages-2000.json](province-ages-2000.json) says how much more or less common each age group is in a province than in
its whole country. [build_province_ages.py](../scripts/build_province_ages.py) adds it up from the maps of
[WorldPop](https://data.worldpop.org/GIS/AgeSex_structures/Global_2000_2020_1km/unconstrained/2000/), *Global age and sex
structures 2000-2020*, unconstrained, one kilometre, year 2000 (CC BY 4.0), over the outlines of the provinces. Reading the maps
needs the Python packages `numpy` and `rasterio`, some fifteen gigabytes of traffic and about 40 minutes; `--check` looks at the
written file and needs nothing. Countries keep the ages of the United Nations table.

- Nine of the seventeen age groups were read, and the others lie between their neighbours.
- The maps give London the ages of the whole country. The United Kingdom therefore comes from the mid-2000 population estimates by
  region of the Office for National Statistics, dataset NM_31_1 on [Nomis](https://www.nomisweb.co.uk/) (Open Government Licence
  v3.0). Paris, Berlin, Tokyo, Seoul and Madrid look young in the maps, as they should; other cities were not all compared.
- For Poland the maps repeat the regional figures of Eurostat for 2000. Elsewhere they rest on whatever census WorldPop had, often one of
  about 2010, moved to the national ages of 2000. That was not checked country by country.
- `national` names 18 countries whose maps know only the country: their provinces open with its ages, as do Aland, Greenland and the
  overseas parts of France.

[pop-tastes.json](pop-tastes.json) says which goods people of some faiths and peoples buy more or less of than others, in
thousandths. It is authored for play from widely known customs, such as little alcohol where a faith forbids it. It is not a
survey, says nothing about any single person, and lists only customs of food, drink and tobacco. Everybody who is not listed buys what is
usual in the country.

## Natural hazards and climate

[hazards.json](hazards.json) is a world grid of 72 rows and 144 columns with cells of 2.5 degrees. It holds only
observations made before 2000; the game reads risks for [disasters](../docs/shocks.md) from it. All sources are
works of the United States government in the public domain, read on 25 December 2026.

| Source | Used for |
|---|---|
| [USGS earthquake catalogue](https://earthquake.usgs.gov/fdsnws/event/1/), magnitude 6 and above, 1950 to 1999 | Strong earthquakes a century within 250 km; deep ones count less |
| [NOAA IBTrACS v04r01](https://www.ncei.noaa.gov/products/international-best-track-archive), 1970 to 1999 | Cyclones of hurricane strength a century within 200 km, and their main month |
| [NOAA NCEI volcano locations](https://www.ngdc.noaa.gov/hazel/view/hazards/volcano/loc-search) | Volcanoes with eruptions in historical times within 150 km |
| [NOAA PSL, CMAP precipitation](https://psl.noaa.gov/data/gridded/data.cmap.html), 1979 to 1999 | Rain a day, its difference from year to year, the wettest month |
| [NOAA PSL, NCEP/NCAR reanalysis](https://psl.noaa.gov/data/gridded/data.ncep.reanalysis.html), 1970 to 1999 | Mean temperature of the warmest month |

`scripts/build_hazards.py DIRECTORY` builds the file with numpy and netCDF4 from downloads named `quake.csv`
(catalogue query as CSV), `ibtracs.csv` (`ibtracs.ALL.list.v04r01.csv`), `volcanoes-1.json` and so on (the pages of the
`volcanolocs` service), `precip.mon.mean.nc` and `air.mon.mean.nc`. The archives are revised from time to time, so a later
download can differ slightly. Rates are stored on a scale on which four steps double them. The catalogues are less
complete for the 1950s and early 1960s, and a large cell hides differences within it. How often an event does damage, and how
much, is an authored game value.

## Movements for self-rule in 2000

[movements-2000.json](movements-2000.json) lists 89 movements in 54 of the 174 countries of a new campaign, keyed by country
and people, with the provinces that each calls its homeland. [build_movements_data.py](../scripts/build_movements_data.py)
writes it from the rows in the script and from [movement-facts-2000.json](movement-facts-2000.json), and `--check` compares them.

| Part | Origin |
|---|---|
| `facts` | Short statements in our own words about the situation on 1 January 2000, each with the page it was read from: mostly Wikipedia articles, then the US State Department's human rights reports on 1999, Human Rights Watch reports of the 1990s, UN documents and a few official or press pages. No text or table is copied |
| `aim`, `language`, `self_rule` | Set by hand after reading those pages. One aim stands for a whole movement, although most had several wings |
| `name`, `with`, `region` | Set by hand where a movement speaks for several peoples (southern Sudan) or for one region of a people that also lives elsewhere (Somaliland, Cabinda, Kosovo) |
| `support`, `organisation`, `memory`, `policy` | Judgements for play from 0 to 100, not opinion polls or measurements |

`war` marks ten movements that were being fought on that day. That fighting went on is in their `facts`, and so is the year
in `since` (Karen 1949, Aceh 1976, Sri Lanka and southern Sudan 1983, Nuba Mountains 1985, Kashmir 1989, Oromo 1992, Ogaden
1994, Shan 1996, second Chechen war 1999); earlier wars of the same peoples are not counted. The strength, the
percent of each province in the fighters' hands and the province with most of the fighting are judgements. Groups under a
ceasefire have no entry (Nagas, Kachin, Casamance, Bougainville, Western Sahara, the PKK after September 1999, the IRA).
Smaller armed groups in Assam and the Niger Delta are left out.

Limits: many facts rest on a single encyclopaedia article. The evidence is weakest for the Rakhine, the Baloch in Iran and
Alsace. The goal of a united Ireland is entered as independence from the United Kingdom, because joining a neighbour is not
in the game yet. Peoples of north-east India and the Chins share one row, whose facts are about the Nagas. The rows imply no
judgement on any claim. `separate` means that the
government did not run the area on that day, whoever has the right to it: Kosovo under UN administration, Abkhazia,
South Ossetia, Transnistria, Nagorno-Karabakh, northern Cyprus, Iraqi Kurdistan, Somaliland and Anjouan.

Further limits: evidence is thin for the Igbo and Pamiri movements and for the Armenians of Javakheti, whose organisation had
mostly fallen apart. The federation asked for by the Turkish Cypriots stands for a loose union of two states. No organised
movement was found for Karakalpakstan, and Adjara was run by a regional leader, so neither has a row. Puntland is
missing because a country holds one movement of each people. The Palestinian territories, New Caledonia and East Timor have no
province of their own in the campaign, and Taiwan is a country there, so they are not in this table.

## Global display atlas

**Editorial correction:** the pinned Natural Earth layer draws de facto control and gives Crimea to Russia. The compiled atlas assigns the peninsula and its settlements to Ukraine, which held it on the start date and to which it still belongs under international law. `build_map_atlas.py` applies this on every build, `--correct` reapplies it to the packaged files, and `--validate` rejects an atlas without it. Other disputed borders keep the source's lines and are marked as disputed on the map; see below.

`map-atlas/` contains a versioned offline Natural Earth atlas: 258 reference
country/territory features, 7,325 settlement records (the game draws 7,323: two were founded later), hydrology and generalized
roads (including source ferry connections), railways and urban outlines. These are modern reference features, not
verified year-2000 geography, simulated infrastructure or additional playable
countries. Raster terrain uses NE2_LR_LC_SR_W, with five tiled detail levels.

Sources are pinned by commit and SHA-256 in `map-atlas-sources.json` and the atlas
manifest. Natural Earth declares its raster and vector data public domain.
The compiler uses the exact dependencies in `scripts/map-requirements.txt`; install
them in a virtual environment. Place the pinned vector checkout at
`SOURCE/ne-vector` and the pinned raster TIFF at `SOURCE/terrain.tif`. Run
`python scripts/build_map_atlas.py --source-dir SOURCE`; add `--check` for an
isolated exact-byte rebuild. `--validate` requires only standard Python.

Vector commit: `ca96624a56bd078437bca8184e78163e5039ad19` in
[natural-earth-vector](https://github.com/nvkelso/natural-earth-vector). Raster
commit: `f04832c819e7a203d159dffe93cd9245332d6b33` in
[natural-earth-raster](https://github.com/nvkelso/natural-earth-raster), file
`10m_rasters/NE2_LR_LC_SR_W/NE2_LR_LC_SR_W.tif`. Required vector source paths
are listed in the checksum lock. Sources are not downloaded by the game.

`map-disputed-borders.json` holds the lines the map draws as neutral dashes.
`scripts/build_disputed_borders.py --source-dir FOLDER` compiles it with standard Python from two
public-domain layers of the same vector commit (`10m_cultural/ne_10m_admin_0_boundary_lines_land`
and `ne_10m_admin_0_boundary_lines_disputed_areas`, `.shp` and `.dbf`). The script and the file both record their
SHA-256 values; `--check` compares a rebuild with the committed file. Pieces that meet are joined,
simplified at 0.012° and rounded to three decimal places.

The selection is editorial. It keeps disputed, undefined and unrecognized lines, lines of control
and claims. It leaves out the lines around Crimea, which is Ukrainian land, claims that arose well
after 2000 such as those in the Donbas, the borders of South Sudan (independent since 2011, so the
Ilemi dispute with Kenya is missing too) and specks too small to see. The lines are modern and have
not been verified for 2000. The atlas outlines have no other corrections for disputed land.

The display projection stays equirectangular: longitude increases eastward and
latitude northward in WGS84 degrees. Country geometry is repaired with
`make_valid`, then simplified as a shared coverage at 0.12°, 0.035° and 0.008°.
Country rings retain holes, are rounded to five decimal places and triangulated
with Earcut. Coastlines come from those country polygon shorelines. Reference
linework is simplified at 0.008°; date-line-crossing line segments are split.
Settlement priorities use source capital flags and cartographic scale ranks.

The 16,200×8,100 source raster is Lanczos-resampled into five 2:1 levels, from
1024×512 through 16,384×8,192. Tiles have 512×512 interiors plus one neighboring
pixel on each edge, with wrapped longitude and clamped polar samples. JPEG output
uses quality 85, no chroma subsampling and no optimizer; mipmaps are produced by
the runtime worker. JSON uses UTF-8, LF newlines, fixed ordering and POSIX source
paths. Exact-byte regeneration has been verified on Linux with the pinned compiler
dependencies; other compiler platforms remain unverified.

## Currencies of January 2000

`currencies-2000.json` holds 152 currencies (ISO code of that time, name, customary sign, units for one US
dollar in millionths, date, source, published or estimated) and what each of the 174 countries used, how its
rate was set and what it was tied to. `scripts/build_currencies.py` writes it from three downloaded files; the
tables at the top of the script hold the choice between sources and the few rates set by hand. How the sources
were chosen, and where they disagree, is in [Currencies and prices](../docs/currencies-and-prices.md#where-the-opening-figures-come-from).

## Named cities

`cities.json` names up to three real places in every province and smaller state: the main city, a port
where there is water for one, and an industrial centre or a second centre. `scripts/build_cities.py --source-dir DIR`
writes it with standard Python; `--validate` checks the committed file without the sources. The file
records the SHA-256 of every source it was built from.

| Source | Used for | Licence |
|---|---|---|
| [Natural Earth 1:10m populated places](https://www.naturalearthdata.com/downloads/10m-cultural-vectors/), version 5.1.2, with ports and coastline | Names, places, people, nearest coast | Public domain |
| [GeoNames](https://download.geonames.org/export/dump/) `cities15000` | Places in provinces where Natural Earth names too few, and figures for towns whose record describes a whole district | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Contains data from GeoNames, changed: selected, renamed and rounded |
| World Bank, World Development Indicators, `SP.POP.TOTL` for 2000; Taiwan from its statistics office | People of the smaller states, in `cities-states.json` | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |

`people` are thousands of inhabitants around 1 January 2000. Where Natural Earth carries the United Nations
figure of an urban agglomeration for 2000, that figure is used. Every other size is an estimate reckoned back
from a later count and is marked `estimate`; so are the sizes of harbour districts ("Port of …"), taken as a
share of their city. Sizes are fitted so that the cities of a province never hold more people than it has.

The choice of places is editorial. Rules pick them; the short tables at the top of the script hold the
exceptions, among them names in English use on 1 January 2000 where the gazetteers give a later one.
The cities of Crimea are Ukrainian; both gazetteers file some of them differently. `look` names the
region whose buildings the map draws and is authored. `sea` and `shore` point
to the most open water near by and are measured on the outlines of the display atlas.
