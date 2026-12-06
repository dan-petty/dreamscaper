# Design

## Context

See `proposal.md` - Why. `TerrainConfig` is a Bevy `Resource` that `ResourcePlugin::build` inserts with `init_resource` (`src/engine/resources/resource_plugin.rs:155`), and `src/game/map.rs:70`, `src/game/unit.rs:19` and `src/game/ui.rs:42` read it through `Res<TerrainConfig>`. The crate also builds for `wasm32-unknown-unknown` (`.github/workflows/ci.yml`, job `build-wasm`), where the browser exposes no filesystem to Rust. `TerrainConfig` already derives `Serialize`, `Deserialize` and `PartialEq`, and `serde_json` 1.0.157 is already a dependency (`Cargo.toml:16`), so the parse needs no new crate.

## Goals / Non-Goals

**Goals:**

- One place holds the terrain values: `assets/data/terrain_config.json`.
- A key that the struct does not declare fails a test and the startup.
- The repository ships no map asset and no config key without a reader.
- The wasm build keeps passing without a loading state.

**Non-Goals:**

- Hot reload of the terrain config while the game runs.
- A map asset loader, a map selection screen or `spawn_points`.
- A mountain tile type and a consumer of a mountain threshold.
- Moving `GameTimeOfDay` or `EnvironmentSettings` into JSON.

## Decisions

- **Embed `assets/data/terrain_config.json` with `include_str!` and parse it in `impl Default for TerrainConfig`.** The const sits in `src/engine/resources/resource_plugin.rs`, the parse goes in a private `fn from_embedded_json() -> Self` that uses `expect` with the file name, and `Default` calls it. The path is `../../../assets/data/terrain_config.json`, relative to `src/engine/resources`, so the file stays under `assets/` and no build script is needed. `include_str!` works on `wasm32-unknown-unknown`, which has no filesystem.
  - Rejected: load the file at runtime through the Bevy `AssetServer`. Map generation would need a loading state that waits for the asset, `ResourcePlugin` would register an asset and a system to copy it into the resource, and a missing or late asset would generate no terrain. `proposal.md` - Feasibility records that no code of `src/` uses `AssetServer` today, so the runtime path adds a mechanism this crate does not have.
- **Add `#[serde(deny_unknown_fields)]` to `TerrainConfig`.** The struct already derives `Deserialize`; the attribute makes `serde_json` return an error for a key that no field names, so the JSON and the struct cannot drift.
  - Rejected: keep serde's default of ignoring unknown keys. A stale key would then keep passing silently, which is the defect that #5 reports for `mountain_threshold`.
- **Remove `mountain_threshold` from the struct and from the JSON.** `evaluate_terrain_sample` never reads it and `TileType` has no mountain variant, so no value of the field can change the terrain.
  - Rejected: add a mountain tile type and a threshold branch in `evaluate_terrain_sample`. That is a gameplay feature outside #5, it needs a new `TileType` variant and a mapping in `src/game/map.rs:55-66`, and the issue asks to remove the dead field.
- **Delete `assets/data/map_default.json`, the type `TileMapAsset`, its `use bevy::reflect::TypePath;` import and its `.init_asset::<TileMapAsset>()` call.** No `AssetLoader` exists for the type, no file of `src/` or `tests/` reads it, and its 5 fields do not match the 7 keys of the JSON. The import goes because `TileMapAsset` is its only user and `cargo clippy --all-targets --all-features -- -D warnings` fails on an unused import.
  - Rejected: write an `AssetLoader` and load the map at runtime. Nothing consumes a map asset, `width` and `height` already come from `TerrainConfig`, and the loader would add a loading state for a file no system reads.
- **Keep the two new tests in `tests/engine_tests.rs`.** That file already covers `TerrainConfig::default()` (`tests/engine_tests.rs:206-219`) and reaches only the public API, so it needs no `pub` constructor: the test parses the file itself with `include_str!("../assets/data/terrain_config.json")` and compares it with `TerrainConfig::default()`. The unknown-key test parses the shipped file into a `serde_json::Value`, inserts one extra key and asserts that `serde_json::from_str::<TerrainConfig>` errors.
- **Drop the `width == 32` and `height == 32` assertions of `test_terrain_config_defaults_and_evaluation`.** They repeat a value of the JSON, so the JSON would stop being the only place that holds it. The new parse test covers the values, and the existing test keeps its evaluation assertions.

## Rejected alternatives

- **Read the file at run time from `assets/` with `std::fs`.** The target `wasm32-unknown-unknown` has no filesystem, and the acceptance criterion of #5 runs the wasm build, so the file must be embedded.
- **Keep `TileMapAsset` for a later map loader.** The struct declares 5 fields, `assets/data/map_default.json` holds 7 keys including `spawn_points` and `environmental_properties`, and `grep -rn TileMapAsset tests` prints nothing, so keeping it preserves a mismatch and a type that no test covers.
- **Keep `mountain_threshold` in the JSON without a field.** `#[serde(deny_unknown_fields)]` makes that parse fail, which is the wanted behavior.
- **Add a separate `serde_json` dev-dependency for the tests.** `serde_json` is a normal dependency (`Cargo.toml:16`), so `tests/engine_tests.rs` already links it; a dev-dependency would name the same version twice.

## Risks / Trade-offs

- [A malformed `terrain_config.json` panics when `ResourcePlugin` builds] → the file is compile-time data and `cargo test` parses it, so a pull request shows the failure before a merge. The `expect` message names `assets/data/terrain_config.json`.
- [An edit to the JSON needs a rebuild] → the struct doc comment and `README.md` name the file and the rebuild, so the cost is written where a contributor looks.
- [The public type `TileMapAsset` and the public field `mountain_threshold` disappear] → `proposal.md` marks the removal **BREAKING**; no file of `src/` or `tests/` names either, so only a crate outside this repository can break.
- [`include_str!` fails the build when the JSON is missing] → the file stays at `assets/data/terrain_config.json` and the path is the only reference, so a move shows up as a compile error, not as a silent default.

## Open Questions

- Whether a map definition comes back as a loaded asset with a map loader: no consumer exists today, so the work starts in a follow-up issue when a map selection screen needs one.
