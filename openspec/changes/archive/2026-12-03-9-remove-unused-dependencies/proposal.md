# Proposal: #9

## Why

`Cargo.toml` declares six crates that no code of `src/` or `tests/` uses: `log`, `env_logger`, `wasm-bindgen`, `js-sys`, `web-sys` and the dev-dependency `assert_approx_eq`. Logging goes through `bevy::log::LogPlugin` (`src/main.rs`). Bevy brings its own `wasm-bindgen` for the web target. The tests compare floats by hand. The unused declarations lengthen the lock file and mislead a reader about what the game needs (#9). The crate `assert_approx_eq` has had no release since 2018-12-19, and Renovate lists it as abandoned on its Dependency Dashboard (#23).

## What Changes

- `[dependencies]` loses `log`, `env_logger`, `wasm-bindgen`, `js-sys` and `web-sys`. `[dev-dependencies]` loses `assert_approx_eq`, so the section goes.
- The feature `wasm` is `["webgl2"]`.
- `Cargo.lock` loses `assert_approx_eq`, `env_logger`, `env_filter`, `jiff`, `jiff-core`, `jiff-static` and `regex`. Each other package keeps its version.
- The row `wasm` of the table of Cargo features in `README.md` says that the feature enables `webgl2`.
- `serde_json` stays: it has no use today, and the terrain-config item needs it (#5).
- The change alters no behavior that a consumer of the game observes. It sets `skip_specs: true`.
- The change fits one pull request. The Windows lock-file item #1 is closed: `Cargo.lock` already holds one `windows` package (0.62.2).

## Impact

- The Dependency Dashboard #23 lists `assert_approx_eq` as abandoned. Renovate drops the entry at its next run, so this change does not close #23.

## Feasibility

- `git grep -nE 'log::|env_logger|wasm_bindgen|js_sys|web_sys|assert_approx_eq' src tests` finds only `bevy::log::LogPlugin`.
- `cargo update --workspace` (cargo 1.100.0) removes only the seven packages above and changes no version.
- `cargo metadata --locked --features wasm` and `cargo tree --locked --target wasm32-unknown-unknown --features wasm` succeed. The direct dependencies are `bevy`, `bytemuck`, `serde` and `serde_json`.
- No code reads the feature `wasm`: `git grep 'feature = "wasm"'` finds nothing. `scripts/build.sh` and the job `build-wasm` of CI build with `--features wasm`, and `webgl2` is the only feature that the target needs.
- The host of this change has no C linker, so `cargo build` and `cargo test` could not run on it. The jobs `check`, `build-desktop` and `build-wasm` of CI run `cargo build`, `cargo test` and the wasm build on the pull request.

## Existing Tool Considered

`cargo machete` and `cargo shear` (both maintained, open) find unused dependencies. The rustc lint `unused_crate_dependencies` also reports them. The change builds no code and deletes no internal code. The `git grep` check in Feasibility confirms each removal at no cost of a new tool.
