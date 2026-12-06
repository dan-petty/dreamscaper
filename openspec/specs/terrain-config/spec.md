# terrain-config Specification

## Purpose

The parameters that drive procedural terrain generation, the file that holds them, and the data files that ship with the crate.

## Requirements

### Requirement: Terrain config is read from the shipped JSON

`TerrainConfig` SHALL take every value from `assets/data/terrain_config.json`, embedded at compile time with `include_str!` and parsed with `serde_json`, and `impl Default for TerrainConfig` SHALL hold no literal of those values.

#### Scenario: The default config matches the shipped file

- **WHEN** `cargo test terrain_config_default_parses_embedded_json` runs
- **THEN** the test passes and `TerrainConfig::default()` equals the `TerrainConfig` parsed from `assets/data/terrain_config.json`

### Requirement: Unknown terrain config keys are rejected

`TerrainConfig` SHALL deny fields that it does not declare, so a key left in `assets/data/terrain_config.json` after the struct changes fails the parse instead of being ignored.

#### Scenario: A stale key fails the parse

- **WHEN** `cargo test terrain_config_rejects_unknown_key` runs
- **THEN** the test passes and `serde_json::from_str::<TerrainConfig>` returns an error for the shipped JSON with one extra key

### Requirement: Unused map and terrain data is absent

The repository SHALL NOT hold `assets/data/map_default.json`, the type `TileMapAsset`, or the field `mountain_threshold`, so every shipped data file has a reader and every config key changes the generated terrain.

#### Scenario: No dead terrain asset remains

- **WHEN** `test ! -f assets/data/map_default.json && ! grep -rq 'TileMapAsset' src/ README.md docs/ && ! grep -rq 'mountain_threshold' src/ assets/ && ! grep -rq 'map_default' README.md docs/` runs
- **THEN** the command exits 0

### Requirement: The crate builds for the wasm target

The crate SHALL compile for `wasm32-unknown-unknown` with the feature `wasm`, so the terrain config needs no filesystem at run time.

#### Scenario: The wasm build passes

- **WHEN** `cargo build --target wasm32-unknown-unknown --features wasm` runs
- **THEN** the command exits 0
