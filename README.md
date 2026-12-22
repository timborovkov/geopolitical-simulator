# Geopolitical Simulator

[![Rust CI](https://github.com/timborovkov/geopolitical-simulator/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/timborovkov/geopolitical-simulator/actions/workflows/ci.yml)

A grand-strategy game written in Rust for macOS, Linux and Windows. Lead one of 15 powers from **1 January 2000** and govern through its institutions, whether that is a parliament, a ruling party, a monarchy or a military council. Pursue national agendas, hold a coalition together and pass laws, build industry, negotiate treaties, face down crises and fight on fronts, while keeping your country fed, solvent and governable. Other governments play by the same rules.

![The world map at the start of a campaign](docs/images/campaign.png)

| Agendas | Decisions | War |
|---|---|---|
| ![National agenda tree](docs/images/agendas.png) | ![A decision with its costs](docs/images/decision.png) | ![Military panel during a war](docs/images/war.png) |

## Status

The game is playable, but it is an early slice of a much larger design. The roadmap tracks **350 proposed requirements across 42 ordered systems**; the [latest audit](docs/development-progress.md) records **10 complete, 140 partial and 200 proposed**.

- **Playable now:** the [grand-strategy campaign](docs/grand-strategy.md), with abstract versions of [statecraft](docs/statecraft.md), [domestic politics](docs/politics.md), [industry and research](docs/industry-and-research.md) and [war](docs/theatres-of-war.md) using authored values; budgets, taxes and borrowing; policies and their delivery; households, population and industry; elections, coalitions and changes of government; saves and exact replay.
- **Playable as a fictional exercise:** bilateral non-aggression agreements.
- **Planned:** the detailed treaty texts, supply routes and unit movement of the [war and diplomacy design](docs/war-and-diplomacy-design.md), and [regional markets and trade](docs/markets-and-trade-design.md).

[Initial-game scope](docs/initial-game.md) describes what is implemented and where it is simplified.

## Getting started

Install [Rust through rustup](https://rustup.rs/) and a native linker. The repository pins its Rust version, which rustup selects for you.

| Platform | Also needed |
|---|---|
| macOS | Xcode Command Line Tools |
| Windows | Visual Studio Build Tools with *Desktop development with C++* |
| Linux | A C compiler and linker. The desktop game also needs an X11 or Wayland session, libxkbcommon (`libxkbcommon-x11-0` on Debian/Ubuntu) and a Vulkan or OpenGL driver |

### Desktop

```sh
cargo run -p desktop --release --locked
```

Pick a power and an ambition on the main menu and click **Begin**. Choose a first agenda, send envoys abroad, then press Space to start the clock. **How to play** in the game and the [grand-strategy page](docs/grand-strategy.md) explain every system. **Campaign setup** offers the **Fiscal and supply crisis** scenario, a world seed and earlier rule sets.

| Key | Action |
|---|---|
| Space | Play or pause |
| 1 to 5 | Game speed |
| N | Advance to the next important event |
| F5 / F9 | Save / load |
| F1 | Controls and interface scaling |
| Escape | Pause and return to the map |

### Terminal

The terminal game needs no graphics support.

```sh
cargo run -p headless --release --locked -- --interactive --country GBR --seed 2000
```

Type `help` for commands. A first session might be:

```text
advance 1
households
budget
preview energy 1
enact energy 1
advance 100
status
save campaign.json
quit
```

To run a reproducible scenario without interaction and verify its replay:

```sh
cargo run -p headless --release --locked -- --country CHN --seed 2000 --days 1827 --verify
```

Both clients accept `--content path/to/pack.json` to load another campaign pack. The [gameplay reference](docs/gameplay-reference.md) covers every bundled variant, control, terminal command and save format.

## About the data

The default campaign combines 29 sourced observations (population for all 15 countries, GDP for 14) with authored game values. North Korean GDP, party positions, political rules and most economic values are authored, not historical fact. Map geography is modern Natural Earth reference data, not a verified map of borders in 2000. The game's source inspector distinguishes sourced from authored values, and the [data notes](data/README.md) record provenance and coverage.

## Repository layout

| Path | Contents |
|---|---|
| `crates/sim-core/` | Deterministic simulation, rules, AI, saves and replay |
| `crates/headless/` | Scenario runner and terminal game |
| `crates/desktop/` | Native egui/wgpu client |
| `data/` | Versioned game content and map geometry |
| `docs/` | Design, research and progress records |
| `scripts/` | Validation and offline data tools (Python 3.11+) |

## Documentation

- **Playing:** [grand strategy](docs/grand-strategy.md), [gameplay reference](docs/gameplay-reference.md), [map](docs/map-presentation.md), [bilateral agreements](docs/bilateral-agreement-slice.md)
- **Roadmap:** [implementation order](docs/implementation-order.md), [requirement register](docs/implementation-register.csv), [development progress](docs/development-progress.md)
- **Design:** [technical overview](docs/technical-research.md), [world-data specification](docs/world-data-specification.md), [war and diplomacy](docs/war-and-diplomacy-design.md), [markets and trade](docs/markets-and-trade-design.md)
- **Research:** [Eversim](docs/eversim-research.md), [comparable games](docs/comparators-research.md), [sources](docs/source-register.csv). This is a snapshot from 2 November 2026 that separates advertised features from verified behaviour and notes gaps in coverage.

## Contributing

Changes reach `main` through pull requests that pass CI. See [CONTRIBUTING.md](CONTRIBUTING.md) for setup, checks and review rules. For a quick check before pushing:

```sh
cargo fmt --all
python3 scripts/validate.py --quick
```

## License

Released under the [MIT License](LICENSE). Bundled third-party data keeps its own terms: World Bank figures need attribution under CC BY 4.0, and Natural Earth map data is public domain. See the [data notes](data/README.md) for details.
