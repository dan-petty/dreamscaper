# Proposal: #123

## Why

Issue #123: `CI gate` in `.github/workflows/ci.yml` averages 51.3 minutes on pull requests (median 62.4 minutes, max 89.3 minutes across 24 successful runs), exceeding the 5-minute (+1-minute tolerance) CI budget. Four factors drive the cost:

1. No path filtering: non-Rust pull requests run the full 3-OS desktop matrix and WebAssembly build.
2. Release-profile fat LTO on pull requests: `Cargo.toml` sets `opt-level = "z"`, `lto = true`, and `codegen-units = 1` on `[profile.release]`, while `[profile.dev]` is already tuned for fast Bevy builds (`opt-level = 1` crate, `opt-level = 3` and `debug = false` dependencies). Running `cargo build --release` and `cargo test --release` performs five full-Bevy fat-LTO links per OS, causing `macos-latest` (7 GB RAM) to thrash for 42 to 61 minutes compiling 17 tests that execute in 0.06 seconds.
3. Redundant Linux runner and serial dependency: `check` compiles dependencies for Clippy, then `build-desktop (ubuntu-latest)` waits (`needs: check`), starts a second runner, installs apt packages again, restores a second cache, and rebuilds.
4. Cross-OS desktop and release builds block every pull request even though the codebase has zero macOS-specific or Windows-specific `#[cfg]` blocks (only one 5-line `#[cfg(target_os = "linux")]` block in `src/main.rs`).

## What Changes

- Add a `changes` job in `.github/workflows/ci.yml` calling `dan-petty/github-workflows/.github/workflows/changes.yml` (pinned at `v0.18.2`) with a `rust` path filter covering `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.cargo/**`, `src/**`, `tests/**`, `assets/**`, and `.github/workflows/ci.yml`.
- Expand the `check` job (`ubuntu-latest`) to run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --verbose`, and `cargo test --doc` using the `dev` profile, gated on `changes.rust`.
- Remove `needs: check` from `build-wasm`, gate it on `changes.rust`, run `cargo check --target wasm32-unknown-unknown --features wasm` on all matching events, and run `cargo build --release --target wasm32-unknown-unknown --features wasm` only on non-PR events (`push` to `main`, weekly `schedule`, `workflow_dispatch`).
- Add weekly `schedule` and `workflow_dispatch` triggers to `.github/workflows/ci.yml`, gate `build-desktop` (`ubuntu-latest`, `windows-latest`, `macos-latest`) on non-PR events where `changes.rust` is true, and run `cargo test` in `dev` profile before a single `cargo build --release` per OS.
- Configure `ci-gate` (`re-actors/alls-green`) with `allowed-skips: check, build-desktop, build-wasm` while requiring `changes` and `workflows` to succeed on every run.
- This change modifies only `.github/workflows/ci.yml` and alters no runtime behavior that a user of `dreamscaper` observes. It sets `skip_specs: true`. It fits one pull request.

## Capabilities

None. The change has no spec delta.

## Impact

- Non-Rust pull requests skip all Cargo jobs and complete `CI gate` in about 1 minute.
- Rust pull requests run Linux `fmt`, `clippy`, and `dev`-profile tests in parallel with WebAssembly `cargo check`, bringing `CI gate` under 5 minutes on a warm cache.
- Cross-platform (`ubuntu-latest`, `windows-latest`, `macos-latest`) and `--release` desktop/Wasm builds continue to verify every Rust push to `main`, weekly scheduled run, and manual `workflow_dispatch` run, with `dev`-profile testing eliminating 42-minute macOS LTO test thrashing.
- CodeQL Default Setup and branch ruleset required check names (`CI gate`) remain unchanged.

## Feasibility

Verified on `origin/main` (`866af44` / `f9571d8`):

- `devops gh run list --repo dan-petty/dreamscaper --workflow CI --limit 25` confirmed mean 52.4 min (PR mean 51.3 min, median 62.4 min, max 89.3 min).
- `devops gh run view 49226791056 --job 151441206931 --repo dan-petty/dreamscaper --log` confirmed a 919 MB warm cache hit followed by 19m 29s in `cargo build --release` and 42m 13s in `cargo test --release` to execute 17 tests in 0.06s total.
- `git grep` on `src/` and `tests/` confirmed only one `#[cfg(target_os = "linux")]` block (`src/main.rs:17-25`) and zero Windows or macOS `#[cfg]` blocks.
- `dan-petty/github-workflows/.github/workflows/changes.yml` at `2aeffdb396d59eb4650747b9769a37ef52647987` (`v0.18.2`) supports `pull_request`, `push`, `schedule`, and `workflow_dispatch`, returning `true` for every filter on `schedule` and `workflow_dispatch`.
- Live ruleset `main` (`id=28085013`) requires `CI gate` and `PR title / Semantic PR title`, so keeping the job name `CI gate` needs no ruleset change.

## Existing Tool Considered

- Chosen: `dan-petty/github-workflows/.github/workflows/changes.yml` (MIT-licensed `dorny/paths-filter` reusable wrapper) and `re-actors/alls-green` (BSD-3-Clause) `allowed-skips`, matching the standard workflow pattern across `dan-petty` repositories.
- No internal code is built or deleted.
