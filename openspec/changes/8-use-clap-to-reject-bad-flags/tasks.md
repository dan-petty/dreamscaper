# Tasks

## 1. Declare the clap dependency

Kind: manifest. Reads: `Cargo.toml`, `Cargo.lock`. Changes: `Cargo.toml`, `Cargo.lock`.

- [ ] 1.1 Add `clap = { version = "4.6", features = ["derive"] }` to `[dependencies]` of `Cargo.toml` and refresh `Cargo.lock` with the resolver of the new dependency
  - Verification: `$ cargo tree -e normal --depth 1` lists a `clap v4.6` line among the direct dependencies of `dreamscaper`, and `$ cargo metadata --locked --format-version 1` exits 0

## 2. Parse the flags with clap

Kind: behavior. Reads: `src/main.rs`, `scripts/run.sh`. Changes: `src/main.rs`.

- [ ] 2.1 Add the unit tests of the parser to `src/main.rs` in a `#[cfg(test)] mod tests`: `Cli::try_parse_from` for `["dreamscaper", "--bogus"]`, `["dreamscaper", "--ticks", "abc"]` and `["dreamscaper", "--headless", "--ticks"]` each returning an error that names the argument; `["dreamscaper", "--headless", "--ticks", "120"]` parsing to headless with the tick limit 120; `["dreamscaper"]` parsing to no headless mode and no tick limit; `Cli::command().render_help()` containing `--headless` and `--ticks`; `-h` and `--help` each returning the help text with exit status 0 and the same text; and `Cli::command().debug_assert()`
  - Verification: `$ cargo test --bin dreamscaper 2>&1 | tail -5` shows the compile error that names `clap` and `Cli`, because the struct and its import land in 2.2
- [ ] 2.2 Replace the `while` loop of `parse_launch_config` (`src/main.rs:35-64`) with the `#[derive(Parser)]` struct `Cli`, whose `#[arg(long)] headless: bool` and `#[arg(long, value_name = "N")] ticks: Option<u64>` fields carry a doc comment as their help line, call `Cli::parse()` from `main`, and delete `parse_launch_config` and `LaunchConfig` so that `main` computes `headless` as `cli.headless || !has_display_server()` and uses `cli.ticks` as the tick limit
  - Verification: `$ cargo test --bin dreamscaper` passes, and `$ cargo clippy --all-targets --all-features -- -D warnings` reports no warning

## 3. Keep the headless fallback behind a pure function

Kind: behavior. Reads: `src/main.rs`. Changes: `src/main.rs`.

- [ ] 3.1 Add the unit tests of `resolve_headless` to the test module of `src/main.rs`: `(false, false)` and `(true, true)` return true, and `(false, true)` returns false
  - Verification: `$ cargo test --bin dreamscaper 2>&1 | tail -5` shows the compile error that names `resolve_headless`, because the function lands in 3.2
- [ ] 3.2 Add `fn resolve_headless(cli_headless: bool, has_display: bool) -> bool` that returns `cli_headless || !has_display`, and pass `resolve_headless(cli.headless, has_display_server())` to the branch of `main`, leaving `has_display_server` (`src/main.rs:16-25`) unchanged
  - Verification: `$ cargo test --bin dreamscaper` passes

## 4. Prove the bounded headless run

Kind: other. Test-only: the tick limit of the headless run already works, and the test holds it. Reads: `src/main.rs`. Changes: `tests/cli_tests.rs`.

- [ ] 4.1 Add `tests/cli_tests.rs` with the integration test `bounded_headless_run_exits_zero`, which spawns `env!("CARGO_BIN_EXE_dreamscaper")` with `--headless --ticks 120`, polls `Child::try_wait` every 100 ms for at most 60 s, kills the child and fails the test at the limit, and asserts exit status 0 and the stdout line `Headless simulation reached target of 120 ticks`
  - Verification: `$ cargo test --test cli_tests` passes in about 2 s, because 120 ticks at the 60 Hz loop take 2 s

## 5. Document headless mode in the README

Kind: documents. Reads: `README.md`, `scripts/run.sh`. Changes: `README.md`.

- [ ] 5.1 Add `### 5. Headless Mode` to `README.md` after `### 4. Cross-Platform Compilation Scripts`, naming `--headless`, `--ticks <N>` and the stop after N updates, `-h`/`--help`, the Linux fallback when `DISPLAY` and `WAYLAND_DISPLAY` are unset, and the targets `scripts/run.sh headless` and `scripts/run.sh ticks <N>`
  - Verification: `$ grep -n -i headless README.md` prints the section heading and the names `--headless`, `--ticks`, `scripts/run.sh headless` and `scripts/run.sh ticks`
- [ ] 5.2 Add `cli_tests.rs` to the `tests/` block of the repository layout of `README.md`, so that the layout lists each test file
  - Verification: `$ grep -n 'cli_tests.rs' README.md` prints the layout line

## 6. Check the branch

Kind: other. The checks of the repository over every file the change touches.

- [ ] 6.1 Run the checks of the repository on the branch and confirm that each one exits 0
  - Verification: `$ cargo fmt --all -- --check` and `$ cargo clippy --all-targets --all-features -- -D warnings` and `$ cargo test` exit 0, and `$ cargo build --target wasm32-unknown-unknown --features wasm` exits 0

## Workflow follow-up

- Pending an agent: after the merge of the pull request of this change, run `cargo test --test cli_tests` and `cargo build --target wasm32-unknown-unknown --features wasm` on `main`, and post one comment on #8 that names the exit status of each command and the line `Headless simulation reached target of 120 ticks` that the integration test asserts.
- The windowed client of `src/main.rs:101-118` stays as it is, and its plugin work is #11; the pull request of #11 opens after this one merges, so no two pull requests are open on `src/main.rs`.
- A script that passes `-h` for headless mode breaks: `--headless` replaces it, and no file of the repository passes `-h`.
