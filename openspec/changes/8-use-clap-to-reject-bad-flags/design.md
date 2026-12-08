# Design

## Context

See `proposal.md` - Why. `src/main.rs` is a binary crate: `LaunchConfig` and `parse_launch_config` are its only `pub` items and no other crate reads them, so the unit tests of the parser live in the same file. The windowed branch of `main` and `has_display_server` stay as they are, and the headless branch already ends the run at the tick limit (`src/main.rs:138-146`).

## Decisions

- **Parse with `clap` 4.6 and the `derive` feature.** `Cli` holds `#[arg(long)] headless: bool` and `#[arg(long, value_name = "N")] ticks: Option<u64>`, and a single-line doc comment on each field (with no `long_help` or `long_about`) is its help line so `-h` and `--help` print identical text. `Cli::parse()` prints the help for `-h`/`--help` and exits 0, and prints a usage error on stderr and exits 2 for an unknown flag, an unparsable value or a missing value, so the change writes no error path of its own.
- **Delete `LaunchConfig` and `parse_launch_config`.** The struct only mirrored the two fields, and `main` reads `cli.ticks` and `resolve_headless(cli.headless, has_display_server())` once, so a second type adds a copy of each value with no reader.
- **Keep the display fallback in the pure function `resolve_headless(cli_headless: bool, has_display: bool) -> bool`.** `main` passes `has_display_server()`, and a unit test passes both booleans, so the test needs no environment change.
- **Put the parser tests in `src/main.rs` under `#[cfg(test)] mod tests`.** A binary crate's items are not visible to a file under `tests/`, and moving the parser into `src/lib.rs` would publish a private concern as library API.
- **Add one integration test in `tests/cli_tests.rs`.** It runs `env!("CARGO_BIN_EXE_dreamscaper")` with `--headless --ticks 120`, polls `Child::try_wait` every 100 ms for at most 60 s, kills the child and fails at the limit, and asserts exit status 0 and the line `Headless simulation reached target of 120 ticks` on stdout. 120 ticks at the 60 Hz loop of `ScheduleRunnerPlugin` take about 2 s, so the limit is 30 times the expected time and a run with no end still fails the test in 60 s.
- **Keep the default features of `clap` (`std`, `color`, `help`, `usage`, `error-context`, `suggestions`) and add `derive`.** The minimum Rust version of clap 4.6 is 1.85 and `bevy` 0.20.1 requires 1.97.1, so clap adds no version constraint, and clap compiles for `wasm32-unknown-unknown` in its own CI.
- **Add `### 5. Headless Mode` to `README.md` after `### 4. Cross-Platform Compilation Scripts`.** It names `--headless`, `--ticks <N>`, the stop after N updates, `-h`/`--help`, the Linux fallback when `DISPLAY` and `WAYLAND_DISPLAY` are unset, and `scripts/run.sh headless` and `scripts/run.sh ticks <N>`.
- **Leave `scripts/run.sh` unchanged.** It already passes `--headless` and `--ticks`, and its `ticks` target now fails loudly on a value that does not parse instead of running forever.
- **Keep the manifest out of the spec.** `openspec/config.yaml` keeps a library choice out of a capability, so `Cargo.toml` and `Cargo.lock` are group 1 of `tasks.md` with `cargo tree` as its proof, and the spec of `cli-arguments` holds the behavior that a consumer of the binary observes.

## Rejected alternatives

- **Fix the hand-written loop in place.** It needs one branch, one message and one test per error case, and it already loses three cases: `src/main.rs:46-51` ignores a parse error, `src/main.rs:52` drops an unknown flag, and the `i + 1 < args.len()` guard of `src/main.rs:46` drops a trailing `--ticks`.
- **Keep `-h` for headless mode with `clap`'s `disable_help_flag`.** It keeps the non-standard behavior that the item removes, and nothing depends on it: `git grep -n -E '\-h\b' -- scripts .github docs README.md` prints no line.
- **Set `DISPLAY` in a unit test instead of extracting `resolve_headless`.** `std::env::set_var` changes the whole process, and `cargo test` runs the tests of one binary in parallel threads, so a test that sets the variable races the others.
- **Move the parser into `src/lib.rs` so `tests/` can call it.** It publishes an argument parser that only the binary uses as library API, and the unit tests in `src/main.rs` reach the same code with no public surface.
- **Use `clap`'s builder API instead of the derive API.** The builder writes the same two flags in a function of more lines, and the issue asks for `#[derive(Parser)]`.
- **Set `default-features = false` on `clap` to shrink the dependency tree.** The default `color` feature pulls `anstream`, whose only target-gated dependency is `anstyle-wincon` under `cfg(windows)`, so it costs the wasm build nothing, and dropping it loses the colored help and errors of a terminal.

## Risks / Trade-offs

- **`clap` fails to compile for `wasm32-unknown-unknown`** → the job `build-wasm` of CI runs `cargo check` and `cargo build` for that target on the pull request, before the merge. If it fails inside `anstream`, set `default-features = false` with `std`, `help`, `usage`, `error-context`, `suggestions` and `derive`; the tests stay as they are.
- **A user who passes `-h` for headless mode gets help instead** → the proposal marks it BREAKING, the README names `--headless` as the flag, and no file of the repository passes `-h`.
- **The integration test spawns a real Bevy app on three operating systems** → it passes `--headless`, so no display is needed on any of them, and the 60 s limit with a kill keeps a hang from blocking CI.
- **Item #11 edits `src/main.rs` too** → its edits are in the windowed block (`src/main.rs:101-118`) and these are in the argument parsing, so neither waits; the two pull requests are not open at the same time.

## Open Questions

- Whether the `Rust: 1.76+` badge and prerequisite line of `README.md` should be raised: `bevy` 0.20.1 already requires 1.97.1, so this change makes the claim no more wrong than it is, and item #10 owns the claims of the README.
