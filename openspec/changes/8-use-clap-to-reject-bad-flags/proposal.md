# Proposal: #8

## Why

`src/main.rs:35-64` parses the arguments of the binary with a hand-written loop, and each of its three defects is silent. A `--ticks` value that does not parse keeps the run unbounded instead of stopping it (`src/main.rs:46-51`), so `scripts/run.sh ticks abc` (`scripts/run.sh:20-23` passes the user value straight to `--ticks`) never exits. A trailing `--ticks` fails the `i + 1 < args.len()` guard and falls through to `_ => {}`. An unknown flag such as `--headles` is dropped the same way, so the windowed client opens. `-h` selects headless mode (`src/main.rs:43`) and there is no `--help`, and the README documents neither headless mode nor `--ticks` (#8).

## What Changes

- `Cargo.toml` declares `clap = { version = "4.6", features = ["derive"] }`, and `Cargo.lock` gains `clap` and its transitive packages.
- `src/main.rs` replaces the loop with a `#[derive(Parser)]` struct `Cli`: `#[arg(long)] headless: bool` and `#[arg(long, value_name = "N")] ticks: Option<u64>`, with a doc comment on each field as its help line. `main` calls `Cli::parse()`.
- An unknown flag, a `--ticks` value that does not parse as `u64` and a `--ticks` with no value each exit with a non-zero status and a usage error on stderr, and name the offending argument.
- **BREAKING**: `-h` and `--help` print the help text and exit 0. `--headless` is the only flag that selects headless mode. No file of the repository passes `-h` for headless: `scripts/run.sh:18` and `scripts/run.sh:23` pass `--headless`.
- The fallback to headless mode when no display server is found stays (`src/main.rs:58`), moved into a pure `resolve_headless(cli_headless: bool, has_display: bool) -> bool` that `main` calls with `has_display_server()`.
- `README.md` gains a "Headless mode" section that names `--headless`, `--ticks <N>` and the stop after N updates, the Linux fallback when `DISPLAY` and `WAYLAND_DISPLAY` are unset, and the targets `scripts/run.sh headless` and `scripts/run.sh ticks <N>`.
- New tests: unit tests in `src/main.rs` for the three usage errors, the parsed values, the rendered help and `resolve_headless`; one integration test in `tests/cli_tests.rs` that runs `env!("CARGO_BIN_EXE_dreamscaper")` with `--headless --ticks 120` and expects exit status 0.
- `scripts/run.sh` and `has_display_server` stay unchanged.
- The change fits one pull request: `Cargo.toml`, `Cargo.lock`, `src/main.rs`, `README.md` and `tests/cli_tests.rs`.

## Capabilities

### New Capabilities

- `cli-arguments`: The flags of the `dreamscaper` binary, the help and usage-error output that a bad invocation produces, the selection of headless or windowed mode, and the bound that `--ticks` puts on a headless run.

### Modified Capabilities

None.

## Impact

- `Cargo.toml` and `Cargo.lock` gain the `clap` dependency with the `derive` feature. The binary's argument parsing, its help output and its exit status for a bad invocation change.
- `LaunchConfig` and `parse_launch_config` go, and `main` reads the fields of `Cli` directly.
- The wasm target compiles the same `src/main.rs`, so `clap` must build for `wasm32-unknown-unknown`.
- A script or a habit that passes `-h` for headless mode breaks; `--headless` replaces it.

## Feasibility

- `git show origin/main:src/main.rs` at `a264c40` shows the premise at each line the issue names: `src/main.rs:43` holds `"--headless" | "-h" => {`, `src/main.rs:46-51` parse `--ticks` and ignore a parse error, `src/main.rs:52` holds `_ => {}`, and `src/main.rs:58` holds `let headless = headless_flag || !has_display_server();`.
- `git grep -n -E '\-h\b' -- scripts .github docs README.md` prints no line, and `scripts/run.sh:18` and `scripts/run.sh:23` pass `--headless`, so no script depends on `-h` for headless mode.
- `scripts/run.sh:21` defaults `TICKS` to 120 and `scripts/run.sh:23` passes the value to `--ticks`, so a mistyped value reaches the parser, as the issue says.
- `grep -n -i headless README.md docs/api.md docs/architecture.md docs/design.md` prints nothing, so the README documents no headless mode today.
- `Cargo.toml:12-16` lists only `bevy`, `bytemuck`, `serde` and `serde_json`, and `git grep -n 'name = "clap' Cargo.lock` prints nothing, so clap is a new dependency.
- The crates.io index entry of `clap` 4.6.10 (published 2026-11-24) reports `rust_version` 1.85 and the features `default = ["std", "color", "help", "usage", "error-context", "suggestions"]` plus `derive = ["dep:clap_derive"]`. The workspace `Cargo.toml` of `clap-rs/clap` states `license = "MIT OR Apache-2.0"`. The index entry of `bevy` 0.20.1 reports `rust_version` 1.97.1, so clap adds no minimum Rust version to the crate.
- The `check` job of `.github/workflows/ci.yml` in `clap-rs/clap` compiles the crate for the target `wasm32-unknown-unknown` on every push. In the tree of `clap_builder` 4.6.10 with its default features, the only dependency gated on a target is `anstyle-wincon` under `cfg(windows)` (through `anstream`), so clap adds no native-only dependency to this crate's wasm build.
- The headless tick system already ends the run with `AppExit::Success` at the limit (`src/main.rs:138-146`) and prints `Headless simulation reached target of {} ticks. Exiting cleanly.`, so the bounded run of the acceptance criteria needs the new parser and a test, not a new exit path.
- A scratch crate with `clap = { version = "4.6", features = ["derive"] }` and the `Cli` struct of this change resolves `clap` 4.6.10 and shows the behavior that the spec asks for. `Cli::try_parse_from` returns `UnknownArgument` for `--bogus` (`error: unexpected argument '--bogus' found`), `ValueValidation` for `--ticks abc` (`error: invalid value 'abc' for '--ticks <N>'`) and `InvalidValue` for a trailing `--ticks` (`error: a value is required for '--ticks <N>' but none was supplied`), each with exit code 2. `-h` and `--help` both return `DisplayHelp` with exit code 0 and the same text, which lists `--headless` and `--ticks <N>`. `Cli::command().debug_assert()` does not panic, and `cargo build --target wasm32-unknown-unknown` of the scratch crate exits 0. The full crate was not built on the planning host, because the host has no native C linker for the system libraries of `bevy`. The implementation runs `cargo fmt`, `cargo clippy --all-targets --all-features`, `cargo test` and the wasm build, and the jobs `check`, `build-desktop` and `build-wasm` of CI repeat them on the pull request.
- No open pull request touches `src/main.rs`: the only other open pull request (#99) changes `.github/workflows/ci.yml`. Item #11 edits the windowed client block of `src/main.rs:101-118` and no other line, so neither item waits on the other; the two pull requests are not open at the same time.

## Existing Tool Considered

`clap` 4.6.10 (MIT OR Apache-2.0, maintained; release of 2026-11-24) with the `derive` feature covers the need: a typed `--ticks <u64>`, a generated `-h/--help` that lists every flag, and a usage error with exit status 2 for an unknown flag, an unparsable value or a missing value. The alternatives check of 2026-11-12 gives the verdict `covers`. Building the same behavior by hand costs one error path, one message and one test per case, and it already failed at three of them.

The change deletes the internal code that the parser replaces: the `while` loop of `parse_launch_config` with its `"--headless" | "-h"`, `"--ticks"` and `_` arms, the `parse_launch_config` function and the `LaunchConfig` struct. It keeps `has_display_server` and `headless_tick_system`.
