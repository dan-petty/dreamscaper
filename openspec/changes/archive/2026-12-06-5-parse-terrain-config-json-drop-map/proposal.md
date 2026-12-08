# Proposal: #5

## Why

The shipped data files have no reader (#5). `TerrainConfig` repeats the values of `assets/data/terrain_config.json` as Rust literals in `src/engine/resources/resource_plugin.rs:98-116`, so an edit to the JSON changes nothing. `assets/data/map_default.json` is described as the "Default 32x32 isometric map definition" in `README.md:69`, and no code reads it. `mountain_threshold` is declared at `src/engine/resources/resource_plugin.rs:93`, set at line 111 and set again in the JSON at line 12, but `evaluate_terrain_sample` (lines 119-146) never reads it and `TileType` has no mountain variant. A contributor who follows the README edits files the game never opens.

## What Changes

- `TerrainConfig::default()` parses `assets/data/terrain_config.json`, embedded with `include_str!` and parsed with `serde_json`, so the JSON is the only place that holds the values and `impl Default for TerrainConfig` holds no literal of them.
- `TerrainConfig` gains `#[serde(deny_unknown_fields)]`, so a key that the struct does not declare fails the parse and the tests.
- **BREAKING** The type `TileMapAsset` and its `.init_asset::<TileMapAsset>()` registration are removed. It has no `AssetLoader` and no reader.
- `assets/data/map_default.json` is deleted, so the repository ships no data file that no code reads.
- `mountain_threshold` is removed from `TerrainConfig` and from `assets/data/terrain_config.json`, so no config key is dead.
- `README.md`, `docs/api.md` and `docs/architecture.md` drop `TileMapAsset` and `map_default.json` and name `terrain_config.json` as the terrain source.
- `tests/engine_tests.rs` gains one test for the embedded parse and one for the rejected key, and loses the assertions that repeat a value of the JSON.
- The change adds no dependency: `serde_json` 1.0.157 is already in `Cargo.toml:16`, and `TerrainConfig` already derives `Deserialize`.
- The change fits one pull request.

## Capabilities

### New Capabilities

- `terrain-config`: Terrain config is read from the shipped JSON, Unknown terrain config keys are rejected, Unused map and terrain data is absent, The crate builds for wasm32

### Modified Capabilities

None. `openspec list --specs` shows `commit-hooks` and `diurnal-cycle`, which this change does not touch.

## Impact

- Code: `src/engine/resources/resource_plugin.rs`, `src/engine/resources/mod.rs`, `tests/engine_tests.rs`
- Data: `assets/data/terrain_config.json` (one key removed), `assets/data/map_default.json` (deleted)
- Documents: `README.md`, `docs/api.md`, `docs/architecture.md`
- API: the public type `TileMapAsset` and the public field `TerrainConfig::mountain_threshold` are gone, so a crate outside this repository that names either stops compiling. No file of `src/` or `tests/` names them.
- Startup: a `terrain_config.json` that does not parse now panics at `ResourcePlugin` startup, where the literals used to hide the mistake. The embedded parse runs in `cargo test`, so a pull request shows the failure.

## Feasibility

- `grep -rn "\.json\|AssetServer\|include_str!" src` prints nothing, so no code of `src/` opens a JSON file and nothing uses the asset server, as the issue says.
- `grep -rn mountain_threshold src assets` prints 3 lines: `src/engine/resources/resource_plugin.rs:93` (the field), `src/engine/resources/resource_plugin.rs:111` (the literal) and `assets/data/terrain_config.json:12` (the key). `evaluate_terrain_sample` at lines 119-146 reads `frequency`, `roughness`, `water_threshold`, `sand_threshold`, `meadow_threshold`, `forest_threshold` and `elevation_scale` only, so the field has no consumer.
- `grep -rn TileMapAsset src` prints 2 lines: `src/engine/resources/resource_plugin.rs:60` (the struct) and `src/engine/resources/resource_plugin.rs:156` (the `init_asset` call). `grep -rn TileMapAsset tests` prints nothing, so no test builds the asset.
- `git show --stat 207b961` lists `assets/data/terrain_config.json | 15 +++` and `src/engine/resources/resource_plugin.rs | 83 ++++++++++++-`, so commit 207b961 added the file and the literals together. `git log --oneline -- assets/data/map_default.json` prints `5f288db feat: scaffold dreamscaper cross-platform isometric RTS engine` only, so the map file came with the first scaffold and no later code read it.
- `assets/data/terrain_config.json` holds 13 keys and `TerrainConfig` declares 13 fields of the same names and the same values (`width` 32, `water_threshold` 0.20, `forest_threshold` 0.85, `theme` `Verdant` and so on), so the embedded parse reproduces the current `Default` values exactly. `TerrainTheme` serializes as `Verdant` (`#[default]` variant of `src/engine/resources/resource_plugin.rs:72-78`), which is the string of the JSON.
- `grep -n serde_json Cargo.toml` prints `16:serde_json = "1.0.157"`, and `Cargo.lock:4872` pins `serde_json` 1.0.157, so no manifest or lock change is needed. The design of the archived change `2026-12-03-9-remove-unused-dependencies` kept the crate for this item.
- `TerrainConfig` already derives `Deserialize` at `src/engine/resources/resource_plugin.rs:81`, so `#[serde(deny_unknown_fields)]` needs no new derive and no new dependency.
- The planning host has no Rust toolchain: `cargo --version` prints `sh: 1: cargo: not found` and `rustc --version` prints `sh: 1: rustc: not found`, so no `cargo test`, `cargo build` or wasm build runs here. The jobs `check`, `build-desktop` and `build-wasm` of `.github/workflows/ci.yml` run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test` and `cargo build --release --target wasm32-unknown-unknown --features wasm` on the pull request.
- `include_str!("../../../assets/data/terrain_config.json")` in `src/engine/resources/resource_plugin.rs` resolves `src/engine/resources` up 3 levels to the repository root, which is where `assets/data/terrain_config.json` sits, so the path needs no build script and no change to `assets/`.

## Existing Tool Considered

`serde_json` 1.0.157 (MIT, maintained, already in `Cargo.toml:16` and `Cargo.lock`) parses the embedded JSON, and the `serde` derive macros already on `TerrainConfig` read it. The change builds no parser and adds no dependency. It deletes these internal items: the type `TileMapAsset` (`src/engine/resources/resource_plugin.rs:58-66`), its `.init_asset::<TileMapAsset>()` call (line 156), the 13 literals of `impl Default for TerrainConfig` (lines 98-116), the field `TerrainConfig::mountain_threshold` (line 93) and its key (`assets/data/terrain_config.json:12`), and the file `assets/data/map_default.json`.

## Dependencies

None.
