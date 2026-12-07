# Proposal: #6

## Why

`GameTimeOfDay` carries three different day/night boundaries. The doc comment and the ambient light curve put day in the first half of the cycle, while `is_daytime()` returns true from 0.2 to 0.7: the HUD shows "Night" while the sun rises, shows "Day" while the light sits at its floor, and tiles keep drying after dusk (#6). The unused tile shader holds a third split. Separately, `update_tile_conditions` moves each tile by a fixed amount per frame, so moisture and temperature change 2.4 times faster at 144 Hz than at 60 Hz.

## What Changes

- `GameTimeOfDay` gains `sun_elevation()`, which returns `sin(normalized_time * 2π)`.
- `is_daytime()` returns `sun_elevation() > 0.0`, that is true for the open interval from 0.0 to 0.5, in place of the range 0.2 to 0.7.
- `advance_time_of_day` takes its light curve from `sun_elevation().max(0.1)`. The values of `EnvironmentSettings::ambient_light` do not change; they now come from one curve.
- The default keeps the start at noon (`current_time: 30.0`, `normalized_time: 0.25`), and its comment reads "Start at noon".
- `update_tile_conditions` becomes `pub`, like `tile_hash` and `select_landscape_feature`, and changes moisture by 0.06 per second and temperature by 0.6 °C per second multiplied by `time.delta_secs()`. The clamps stay (moisture 0.1 to 1.0, temperature 5.0 to 35.0 °C), and the rates keep the speed that 60 Hz has today.
- The comments of `tests/engine_tests.rs` and of `src/engine/resources/resource_plugin.rs` state the 0.0 dawn / 0.25 noon / 0.5 dusk / 0.75 midnight mapping.
- New tests: the day/night boundary at seven normalized times, the night floor of the ambient light, equal drift over 1 s at 30 Hz and at 120 Hz, and the clamps of the drift.
- `assets/shaders/tile_dynamic.wgsl` keeps its own split. No code loads it and #11 deletes the file, so this change does not touch it.
- The change fits one pull request.

## Capabilities

### New Capabilities

- `diurnal-cycle`: the day/night boundary of the clock, the ambient light curve that follows the sun, and the tile moisture and temperature drift that the clock drives.

### Modified Capabilities

None: `openspec list --specs` holds only `commit-hooks`, which this change does not touch.

## Impact

- `src/engine/resources/resource_plugin.rs`, `src/game/map.rs`, `tests/engine_tests.rs`.
- New public API: `GameTimeOfDay::sun_elevation()` and `dreamscaper::game::map::update_tile_conditions`.
- `src/game/ui.rs` reads `is_daytime()` for the HUD label and needs no edit; its label follows the corrected predicate.
- No dependency, manifest or asset change. `docs/design.md` already says that moisture accumulates at dusk and night, which the corrected predicate now does.

## Feasibility

- The cited code is at `main` 5a802eb as the issue states: `git log -1` shows that `resource_plugin.rs`, `map.rs`, `tests/engine_tests.rs` last changed in `207b961` (2026-09-15) and the shader in `5f288db` (2026-09-14), both before `5ab3ca3`. The doc comment is `resource_plugin.rs:14`, `is_daytime()` is lines 29-31, the light curve lines 165-168, `update_tile_conditions` is `map.rs:205-219`, the shader split `tile_dynamic.wgsl:49-52`, and the test comments `tests/engine_tests.rs:63` and `:67`.
- `git grep -n tile_dynamic` finds only the header of the file itself and the tree of `README.md`: no material or system loads the shader.
- The boundary holds in f32, the type of `normalized_time`: `sin(0.5 · 2π)` evaluates to `-8.742278e-08`, so 0.5 is night as the doc comment says, and `sin(0.1 · 2π)`, `sin(0.25 · 2π)` and `sin(0.45 · 2π)` are positive.
- The drift test numbers hold in f32 arithmetic: 30 steps of 1/30 s end at moisture 0.43999988 and 20.600014 °C, 120 steps of 1/120 s at 0.44000077 and 20.599899 °C, so both lie within 1e-3 of 0.44 and 20.6. The per-frame code of today ends at 0.47 and 20.3 °C over 1 + 30 updates and at 0.38 and 21.2 °C over 1 + 120, so the test finds a frame-rate effect.
- `bevy_time` 0.20.1 (`Cargo.lock:1775-1777`, `bevy` 0.20.1 in `Cargo.toml:13`) gives the first update of `Time<Real>` a delta of zero (`src/real.rs:99-105`), so each run of the test needs one warm-up update to drift for exactly 1 s.
- The host of this change has no Rust toolchain (`cargo: not found`), so `cargo test`, `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings` and the wasm build run in the jobs "Code Quality & Lint", "Desktop Matrix" and "WebAssembly Build (wasm32)" of CI on the pull request.

## Existing Tool Considered

The alternatives check of 2026-11-12 in the issue found no open, maintained crate that defines a canonical day/night boundary for this resource or per-second drift for a Bevy component; its searches for a Bevy day/night plugin returned no library. The change builds no library: it edits about 40 lines of three files, which costs about 2k tokens and one hour to write, keep and fix. The existing tool that the test uses is `bevy_time`'s `TimeUpdateStrategy::ManualDuration` (0.20.1). The change deletes no internal code: it replaces the body of `is_daytime()`, the light-curve expression of `advance_time_of_day` and the per-frame increments of `update_tile_conditions`.
