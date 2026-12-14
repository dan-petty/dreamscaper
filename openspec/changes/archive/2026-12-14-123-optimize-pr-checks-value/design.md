# Design

## Decisions

- **Path filter with `changes.yml` (`v0.18.2`)**: Call `dan-petty/github-workflows/.github/workflows/changes.yml` at the already-pinned `v0.18.2` commit (`2aeffdb396d59eb4650747b9769a37ef52647987`) so Renovate keeps it aligned with `lint.yml`. The `rust` filter includes `assets/**` because `src/engine/resources/resource_plugin.rs` embeds `assets/data/terrain_config.json` at compile time, and `.github/workflows/ci.yml` so edits to the workflow always exercise the Rust jobs.
- **Keep job ID `check` with a fresh cache key (`check-test`) for merged Linux lint and tests**: Combining `cargo fmt`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --verbose`, and `cargo test --doc` into `check` avoids booting a second Linux runner, removes a duplicate `apt-get` install, shares one `Swatinem/rust-cache` cache, eliminates `needs: check` serialization, and stays compatible with `#93`. Setting `key: check-test` (and `${{ matrix.target }}-v2` on `build-desktop`) avoids exact hits on pre-existing Clippy-only or release-only caches that would otherwise cause `Swatinem/rust-cache` to skip saving newly compiled `dev`-profile test dependencies.
- **Use `dev` profile for tests on both PR and post-merge runs**: `Cargo.toml` already configures `[profile.dev]` (`opt-level = 1`) and `[profile.dev.package."*"]` (`opt-level = 3`, `debug = false`) for fast Bevy builds without LTO. Running `cargo test` without `--release` keeps full test coverage while eliminating parallel fat-LTO linking of four test binaries.
- **Run `wasm32` `cargo check` on PRs and `--release` only off PRs**: `cargo check --target wasm32-unknown-unknown --features wasm` catches WebAssembly compilation and feature errors in ~3 seconds warm cache; `cargo build --release` runs on `push` to `main`, weekly `schedule`, and `workflow_dispatch`.
- **Move `build-desktop` cross-OS matrix and `--release` builds off PRs**: Run `ubuntu-latest`, `windows-latest`, and `macos-latest` on `push` to `main` (when `changes.rust` is true), weekly `schedule` (`0 6 * * 1`), and `workflow_dispatch`, executing `cargo test` in `dev` profile and a single `cargo build --release` per OS.
- **Keep `permissions: {}` at workflow level**: Grant only `contents: read` (and `pull-requests: read` on `changes`) per job, satisfying `zizmor`.

## Rejected alternatives

- **Keep `windows-latest` and `macos-latest` on Rust PRs (with `dev` profile)**: Rejected. Cold Bevy builds on `Cargo.lock` updates still take 15–20 minutes on Windows/macOS and incur 10x macOS runner billing on every Rust PR despite zero macOS-specific `#[cfg]` code and zero macOS-only bugs in repository history.
- **Disable LTO in `[profile.release]` of `Cargo.toml`**: Rejected. Release artifacts should retain `opt-level = "z"`, `lto = true`, and `codegen-units = 1`; switching CI tests to `[profile.dev]` fixes CI speed without degrading shipped release binaries.
- **Replace CodeQL Default Setup with a custom path-filtered workflow**: Deferred by owner decision; CodeQL Default Setup stays untouched in this change so security scanning policy is unchanged.
