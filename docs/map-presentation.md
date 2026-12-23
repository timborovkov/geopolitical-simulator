# Global map presentation

## Approved direction

The World screen is a fixed, north-up overhead atlas inspired by grand-strategy
cartography. Shaded terrain, restrained political tints, thin borders and
zoom-dependent settlement labels provide geographic detail. Compact controls and
a closable inspector leave the map central. No camera tilt or rotation is planned.

## Implementation contract

The desktop remains Rust/eframe/wgpu. Display-only geographic identities are
separate from simulation countries and sovereign authority. Reference countries
outside a scenario have no fabricated reports or government actions. Reference
infrastructure defaults off and is neither transport simulation nor verified
year-2000 geography. All layers preserve source attribution and temporal limits.

The offline compiler pins Natural Earth inputs, records checksums and produces
versioned assets: terrain tiles, country meshes, three vector detail levels,
settlements, hydrology and generalized infrastructure. Terrain tiles have mipmaps
and edge gutters. Packaged assets must remain below 250 MB; the runtime requires
no network. Missing assets retain the simplified-map fallback with a diagnostic.
The intended tile-cache bounds are 128 MiB GPU and 64 MiB decoded CPU memory.

World-scale labels prioritize countries; regional zoom adds capitals and major
cities; closer zoom adds further settlements and optional reference urban areas,
roads and railways. Label collision rejection takes priority over completeness.

## Interface

The campaign map fills its central viewport without outer scrolling or permanent
analytical sidebar. A national emblem with a resource bar, a clock, the ministry rail,
alerts, the outliner and a map desk with a small world map remain visible. Country search and file controls move to menus. One inspector
shows the selected country or settlement.
Map modes cover politics, economy, war and published statistics; the
[campaign document](grand-strategy.md#map-modes) lists them.
Political is the default in the grand-strategy campaign. Ministries open in a panel
docked beside the map, and a legend explains modes that need one.
Navigation history preserves the camera, layers and reference selection.

## Living marks

Marks are small plates beside capitals, towns or regions. They only read the simulation
and never change it. Each explains itself on hover and opens the panel that deals with it.

| Mark | Source | Appears from |
|---|---|---|
| Crises, uprisings, coups, embassy incidents | Crisis, politics and embassy state | World view; the gravest pulse |
| Market shocks and bad harvests | Announced market events, by region | Large regions |
| Flashpoints | Heat of each long dispute | World view when hot, closer when calm |
| Strikes, sanctions, your envoys, your great projects | Politics, trade, diplomacy, research | Continents |
| Protests, broken relations | Politics, embassies | Regions |
| Your embassies, your building sites | Embassies, industry | Single countries |
| Armed forces with their strength | National forces | World view, War fronts mode only |

A place shows one plate far out and up to seven close up, the heaviest first. Plates never
cover each other or a front. Country names give way only to marks of some weight. A building
site stands in its [province](provinces.md); a crew in training stands near a larger town as a symbol.
Secret operations, the resolve of a rival in a crisis and foreign great projects are not shown.

Trade streams join capitals for the nine largest flows of the selected power. Their amounts are
the simulation's yearly estimates; grey, still lines are goods that sanctions hold back. Their
course is a symbol, not a shipping route.

New marks need one function in the `SOURCES` list of `map_life.rs`. Placement, hover, clicks and
motion are shared. `map_disputed::hatch` fills any outline with hatching.

![The same view before (top) and after (bottom) the living map](images/living-map.jpg)

## Disputed borders

Disputed and undefined borders, lines of control and the extent of claims are drawn as neutral
dashes from regional zoom on, and hovering says who disagrees. The dashes take no side. Crimea is
Ukrainian land and is hatched: the modern reference data finds it under Russian occupation since
2014, while at the 2000 start it is governed from Kyiv. No line cuts it off from Ukraine.

## Motion, comfort and speed

The sea drifts slowly at 20 frames a second while the window has the focus. If frames take far
longer than that, the movement rests for two minutes. A dragged map glides on when it is thrown.
Settings has three choices: reduced map motion stills all of this, lower map detail drops fine
relief, waves and surf, and the colour-blind safe map draws ratings from orange to blue. Modes
that show whose land is whose keep the national colours.

## Acceptance and evidence

Validate reproducible assets, input checksums, holes, islands, shared borders,
antimeridian geometry, tile seams and missing assets. Exercise pan/zoom, picking,
reference-only inspectors, keyboard ownership and history without changing
campaign bytes. Inspect global regions at 1280×800, 1920×1080 and scaled 4K.
Record asset/cache sizes and frame times with hardware/backend identification;
60 FPS is a hardware-baseline target, not a software-renderer promise.

Run the standard repository validator and distinguish Linux native evidence from
other-platform CI. Update [development progress](development-progress.md) with
actual results. Existing requirement IDs/statuses remain authoritative in the
[register](implementation-register.csv); visual infrastructure does not complete
transport or economic simulation requirements.

## Current implementation and reproduction

The global atlas is implemented with 258 reference features and 7,325 settlements.
The packaged assets total approximately 80.3 MB. Sources, compiler dependencies,
rebuild commands and historical limits are documented in [data notes](../data/README.md).
Five raster pyramid levels have 512-pixel interiors and one-pixel gutters; runtime
mipmaps are decoded off-thread. Three country mesh levels use shared-coverage
simplification. Per-country colors use a fixed uniform palette compatible with
eframe's default GPU limits. Labels, marks, dashes and reference lines are clipped CPU
presentation overlays; country geometry, borders, terrain and sea use the custom GPU callback.

The World screen uses the new map during an active campaign. Initial mandate
setup and the full country analytical screen retain the existing overview.
The bottom Map menu retains water/division search and provenance; Find place
searches global reference countries and settlements. A selected settlement or
reference country opens a closable inspector. Treasury in the HUD uses current
owned reporting credits; needs/approval retain their public release date.

Run `STATECRAFT_MAP_BENCHMARK=1` with the native desktop and begin a paused
campaign to measure the same 420-frame Europe/Asia/America/Pacific route (60 warmup
frames, 360 measured intervals). It logs adapter identity, frame-interval p50/p95,
and bounded tile-cache occupancy. The benchmark changes presentation only.
It also prints the processor time spent in the map code as `MAP_CANVAS`.

On a software renderer (Mesa llvmpipe on four processors, 1440×940, the route above in the
map preview) the median frame took 64.7 ms, against 67.3 ms before the sea, relief, marks and
dashes were added; the 95th percentile was 91.9 ms against 94.1 ms. With lower detail the median
was 61.0 ms. The map code itself took 1.4 ms of each frame before and after. The gain comes from
not shading sea that land will cover. No graphics chip was available, so 60 frames a second on a
laptop remains to be confirmed.

`STATECRAFT_MAP_PREVIEW="mode,lon,lat,zoom"` opens the map alone for such work.
Native evidence and remaining limitations are recorded in [map validation](map-validation.md)
and development progress.

![Native Linux terrain and contextual inspection](images/campaign.png)

