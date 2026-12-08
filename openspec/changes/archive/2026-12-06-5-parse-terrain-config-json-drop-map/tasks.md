# Tasks

## 1. Parse the shipped JSON and reject unknown keys

Kind: behavior. Reads: `src/engine/resources/resource_plugin.rs`, `tests/engine_tests.rs`, `assets/data/terrain_config.json`. Changes: `src/engine/resources/resource_plugin.rs`, `tests/engine_tests.rs`.

- [x] 1.1 Add `terrain_config_default_parses_embedded_json` and `terrain_config_rejects_unknown_key` to `tests/engine_tests.rs`. The first asserts that `TerrainConfig::default()` equals `serde_json::from_str::<TerrainConfig>(include_str!("../assets/data/terrain_config.json"))`. The second parses that file into a `serde_json::Value`, inserts one key that `TerrainConfig` does not declare, and asserts that `serde_json::from_str::<TerrainConfig>` returns an error
  - Verification: `$ cargo test terrain_config` reports `terrain_config_rejects_unknown_key` failing, because serde ignores the unknown key until 1.2 lands, and `terrain_config_default_parses_embedded_json` passing, because the literals of `impl Default` still equal the file
- [x] 1.2 Add the attribute `#[serde(deny_unknown_fields)]` above `pub struct TerrainConfig`, below its derive line, so a key that the struct does not declare fails the parse
  - Verification: `$ cargo test terrain_config` passes both tests
- [x] 1.3 Replace the 13 literals of `impl Default for TerrainConfig` with `const TERRAIN_CONFIG_JSON: &str = include_str!("../../../assets/data/terrain_config.json");` and a private `fn from_embedded_json() -> Self` that parses that const with `serde_json::from_str` and `expect`s a message naming the file; `Default` calls it. Replace the `config.width == 32` and `config.height == 32` assertions of `test_terrain_config_defaults_and_evaluation` with assertions that repeat no value of the JSON
  - Verification: `$ cargo test` passes, and `$ grep -q 'include_str!.*assets/data/terrain_config.json' src/engine/resources/resource_plugin.rs` exits 0
- [x] 1.4 Document the source in the doc comment of `TerrainConfig`: the values live in `assets/data/terrain_config.json`, which is embedded at compile time, so an edit needs a rebuild
  - Verification: `$ grep -n 'assets/data/terrain_config.json' src/engine/resources/resource_plugin.rs` prints at least 2 lines, among them the doc line of `TerrainConfig` and the `include_str!` line

## 2. Remove the dead map asset and mountain threshold

Kind: other (deletion). Reads: `src/engine/resources/resource_plugin.rs`, `src/engine/resources/mod.rs`, `assets/data/terrain_config.json`, `assets/data/map_default.json`, `README.md`, `docs/api.md`, `docs/architecture.md`. Changes: `src/engine/resources/resource_plugin.rs`, `src/engine/resources/mod.rs`, `assets/data/terrain_config.json`, `README.md`, `docs/api.md`, `docs/architecture.md`; deletes `assets/data/map_default.json`.

- [x] 2.1 Remove the field `mountain_threshold` from `TerrainConfig` and the key `"mountain_threshold"` from `assets/data/terrain_config.json`, so the embedded parse of 1.3 still succeeds
  - Verification: `$ cargo test` passes, and `$ git grep -n mountain_threshold -- src assets` prints nothing
- [x] 2.2 Delete `assets/data/map_default.json`, the struct `TileMapAsset`, the `use bevy::reflect::TypePath;` import that only it uses and the `.init_asset::<TileMapAsset>()` call, and correct the module doc of `src/engine/resources/resource_plugin.rs:1` and of `src/engine/resources/mod.rs:1`, which name asset loaders
  - Verification: `$ test ! -f assets/data/map_default.json` exits 0, `$ git grep -n TileMapAsset -- src tests README.md docs` prints nothing, and `$ cargo clippy --all-targets --all-features -- -D warnings` exits 0
- [x] 2.3 Update `README.md` (the Resources row of the module table and the `assets/data` entry of the repository layout), `docs/api.md` (replace the `TileMapAsset` asset bullet with `TerrainConfig` under Resources) and `docs/architecture.md` (the Resources bullet), so each names `assets/data/terrain_config.json` and no removed item
  - Verification: `$ git grep -n -E 'TileMapAsset|map_default' -- README.md docs` prints nothing, and `$ git grep -c terrain_config.json -- README.md docs` prints a count of at least 1 for `README.md`, `docs/api.md` and `docs/architecture.md`

## 3. Check the wasm build and the CI commands

Kind: other.

- [x] 3.1 Build the crate for the wasm target with the feature `wasm`
  - Verification: `$ cargo build --target wasm32-unknown-unknown --features wasm` exits 0
- [x] 3.2 Run the format, lint and test commands of `.github/workflows/ci.yml`
  - Verification: `$ cargo fmt --all -- --check && cargo clippy --all-targets --all-features -- -D warnings && cargo test` exits 0
- [x] 3.3 Run the acceptance check of the requirement "Unused map and terrain data is absent" over the merged tree
  - Verification: `$ test ! -f assets/data/map_default.json && ! grep -rq 'TileMapAsset' src/ README.md docs/ && ! grep -rq 'mountain_threshold' src/ assets/ && ! grep -rq 'map_default' README.md docs/` exits 0

## Workflow follow-up

- Archive the change in the last commit of the pull request with `devops openspec archive 5-parse-terrain-config-json-drop-map`.
- Pending an agent: run `cargo test terrain_config` on `main` after the merge and post the result in one comment; the check passes when `terrain_config_default_parses_embedded_json` and `terrain_config_rejects_unknown_key` both pass.
