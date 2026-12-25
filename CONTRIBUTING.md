# Contributing

This repository contains research documents and an initial playable Rust game. `sim-core` owns deterministic rules and content validation, `headless` provides the scenario runner and terminal game, and `desktop` presents the native egui/wgpu client. Behavioral tests cover accounting, policy implementation, commands, political transitions, persistence and replay.

## Rust development

Install [rustup](https://rustup.rs/) and your platform's native linker:

| Platform | Also needed |
|---|---|
| macOS | Xcode Command Line Tools |
| Windows | Visual Studio Build Tools with *Desktop development with C++* |
| Linux | A C compiler and linker. The desktop game also needs `pkg-config` and the ALSA headers for sound (`libasound2-dev` on Debian/Ubuntu), an X11 or Wayland session, libxkbcommon (`libxkbcommon-x11-0` on Debian/Ubuntu) and a Vulkan or OpenGL driver |

The repository pins the Rust toolchain, rustfmt and Clippy in `rust-toolchain.toml`. Keep `Cargo.lock` committed, including when only local workspace packages are present.

Run from the repository root:

```sh
python3 scripts/validate.py
```

This requires Python 3.11+ (use `python` on Windows). It runs every check, including document consistency, Rust documentation, the release runner and long replays. Use `--quick` for the subset that pull requests must pass, which skips release builds and the replay and recovery checks. Dependent build, lint and test commands complete first. Independent in-memory recovery examples then use four bounded workers; every original command and its complete output remain grouped in input order, and any nonzero result fails validation. Use `--recovery-workers 1` to run those examples serially when diagnosing a failure. Only the memory-only recovery example is eligible; future commands that write saves or depend on another case must remain serial. Use `--docs-only` for document-only changes. It has no third-party Python dependencies and works from any current directory.

Individual Rust commands:

```sh
cargo run --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --release --locked
```

The test profile compiles `sim-core` at optimization level 3 because the long campaign/replay checks run several times faster that way, retaining debug assertions and overflow checks. Dependencies are optimised as well, because the interface tests draw and decode a lot. Link-time optimisation is off, which saves a third of the build and hardly slows the tests. The other workspace packages keep their default test settings, and the release runner separately validates the production build. Hosted validation allows 360 minutes per operating system for cold builds and the expanded transactional campaign/recovery suite.

The files in `crates/sim-core/tests/` are modules of two test programs, `strategy.rs` and `foundation.rs`, because building each file as its own program took most of an hour. The `sim-tests` package builds them, so that the tests themselves are not optimised, which took longer than building the simulation. List a new test file in one of the two programs; the validator fails when one is missing. Run one topic with `cargo test -p sim-tests --test strategy provinces::`.

Use `cargo fmt --all` to apply formatting. Add meaningful behavioral tests as game systems are implemented. A passing empty test harness only verifies the initial workspace compiles. GitHub Actions runs the quick checks on Linux for pull requests, and the full validation on macOS, Linux and Windows nightly; platform checks are only confirmed after those jobs run. CPU UI rendering tests cover the current screens without a GPU. Native interaction checks require a display; [packages](docs/packaging.md) are built and started by their own workflow, and installers remain future work.

Dependencies are checked by [cargo-deny](https://embarkstudios.github.io/cargo-deny/) for known vulnerabilities, licences and sources, using `deny.toml`. It runs when dependencies change and weekly. Run it locally with `cargo install cargo-deny --locked` and `cargo deny check`. Dependabot proposes monthly updates to Cargo dependencies and GitHub Actions. Actions are pinned to commit hashes, with the version in a comment.

Keep the simulation independent of graphics, databases, networking and wall-clock time. Follow the boundaries in the [technical overview](docs/technical-research.md); introduce additional crates and dependencies as implemented features require them.

## Native launch check

After the release build, run `python3 scripts/check_native_launch.py`. On Linux use a display or `xvfb-run -a -s "-screen 0 1600x1000x24" python3 scripts/check_native_launch.py` with Mesa/Vulkan and the X11 keyboard runtime (`libxkbcommon-x11-0` on Debian/Ubuntu) installed. The launcher uses an isolated temporary working directory, requires a nonuniform screenshot read back from the actual wgpu viewport and waits for a clean process exit. It refuses missing reports, failed exits, hangs and unexpected files. `--report NEWFILE.json` retains the platform, backend, adapter, dimensions and executable hash without overwriting existing evidence.

The underlying `desktop --developer --native-launch-check NEWFILE.json` mode opens the ordinary start screen with default preferences and the real map renderer, requests renderer readback and closes without starting or advancing a campaign. It writes its report only after the native event loop returns successfully. The `frames` counter records app updates, including any extra egui layout passes; it is not a GPU presentation or performance counter. Readiness comes from actual image readback and a clean exit. This is a launch check, not full interaction, installer or platform certification. The nightly workflow runs it on each supported operating system after full validation. A configured check is not a passing result; record observed platform outcomes separately.

## Documents and review

Keep requirements in `docs/implementation-order.md` synchronized with `docs/implementation-register.csv`. Preserve stable IDs and update the requirement count when adding or removing requirements. Keep source citations and evidence limitations explicit.

Before committing, run `python3 scripts/validate.py` for code, manifests, toolchain, validation or CI changes; use `--docs-only` for document-only edits. The document checks compare each requirement's ID, priority, subsystem, order and text between Markdown and CSV, summary counts, source counts, CSV structure and local Markdown file links. They do not verify remote URLs or Markdown fragment anchors. Review `git status --short` and the full diff, including new files, for unintended files or credentials. Keep build output and secrets ignored; keep `Cargo.lock` tracked.

Use descriptive commits and focused branches; do not rewrite shared history without authorization. After an authorized push, verify the remote commit and inspect the configured CI checks. Large work can be a stack of pull requests: the CI check runs only on the one whose base is `main`. When the one below has merged, set the next one's base to `main` and push to it or start the Rust CI workflow on its branch; the check is required before merging. There is no release process yet; the [Packages workflow](docs/packaging.md) only keeps builds as artifacts.

## Pull requests and branch protection

`main` accepts changes only through pull requests. It cannot be deleted or force-pushed, and merging needs the **CI** status check. That check covers the same ground as `validate.py --quick` on Linux, and runs only what a change can affect:

| Files changed | What runs |
|---|---|
| Only `docs/` or Markdown | Document checks |
| Anything else, such as `crates/desktop` or `scripts` | Also data checks, formatting, Clippy, client tests and Rust docs |
| `crates/sim-core`, `crates/sim-tests`, `data`, the Cargo files, the toolchain or the CI workflow | Also the simulation tests, in parallel jobs |

Code that already passed is not tested again: each passing run is remembered by a hash of the files it covered, so a documentation commit on a pull request that already passed takes about a minute. A pull request sees its own passes and those of `main`. The three longest simulation tests, `NIGHTLY` in `scripts/simulation_tests.py`, run only in the nightly full validation and when CI is started by hand. The parts of the others are balanced by `scripts/simulation_test_seconds.json`; when they drift apart, save their logs and run `python3 scripts/simulation_tests.py learn LOG...`. Start **Rust CI** by hand from the Actions tab to run everything regardless.

The **Full validation** workflow adds release builds, long replay and recovery checks, and native launch checks on Linux, macOS and Windows. It runs nightly when `main` has new commits, and does not block merging. Start it by hand from the Actions tab before merging changes to simulation rules, saves, replay or platform code.

No approving review is required, so a sole maintainer can merge their own work. The rules are recorded in [`.github/rulesets/main.json`](.github/rulesets/main.json); GitHub does not read that file, so change the ruleset in the repository settings and the file together.
