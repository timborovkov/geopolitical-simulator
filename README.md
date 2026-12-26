# Geopolitical Simulator

[![Rust CI](https://github.com/timborovkov/geopolitical-simulator/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/timborovkov/geopolitical-simulator/actions/workflows/ci.yml)

A grand-strategy game in Rust for macOS, Linux and Windows. Lead any of 174 countries from **1 January 2000**, as a democracy, a single-party state, a monarchy or a military regime.

![The world map at the start of a campaign](docs/images/campaign.png)

| Focus trees | Decisions | War |
|---|---|---|
| ![National focus tree](docs/images/focus-tree.png) | ![A decision with its costs](docs/images/decision.png) | ![Military panel during a war](docs/images/war.png) |

## Download and play

Ready-to-run builds for Windows, macOS and Linux are attached to runs of the [Packages workflow](https://github.com/timborovkov/geopolitical-simulator/actions/workflows/package.yml), under **Artifacts** (GitHub sign-in needed). Unpack one and open Statecraft.

The builds are not signed, so Windows and macOS warn before the first start. [How to open them, and where saves are kept](docs/packaging.md).

## Play from source

Install [Rust](https://rustup.rs/) and your platform's C linker ([details](CONTRIBUTING.md#rust-development)), then run:

```sh
cargo run -p desktop --release --locked
```

Pick a power and an ambition, click **Begin**, and press Space to start the clock. F1 lists the controls, and the [grand-strategy guide](docs/grand-strategy.md) explains every system. There is also a [terminal version](docs/gameplay-reference.md).

## Status

Playable, but an early slice of a much larger design: 10 complete, 158 partial and 182 proposed, out of **350 proposed requirements across 42 ordered systems**. See the [latest audit](docs/development-progress.md).

Most economic and political values are authored for the game, not historical fact, and the map uses modern reference borders. The [data notes](data/README.md) list what is sourced.

## More

[Documentation](docs/README.md) · [To-do list](docs/todo.md) · [Roadmap](docs/implementation-order.md) · [Contributing](CONTRIBUTING.md)

Released under the [MIT License](LICENSE). Bundled [third-party data](data/README.md) keeps its own terms, including CC BY 4.0 attribution for World Bank figures.
