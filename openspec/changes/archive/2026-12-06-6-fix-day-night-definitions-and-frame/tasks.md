# Tasks

## 1. One sun curve for day and night

Kind: behavior.

- [x] 1.1 Add `test_is_daytime_follows_sun_elevation` to `tests/engine_tests.rs`: one clock, `normalized_time` set in turn to 0.0, 0.1, 0.25, 0.45, 0.5, 0.55 and 0.75, asserting `is_daytime()` as false, true, true, true, false, false and false
  - Verification: `$ cargo test --test engine_tests` reports the new test failing at 0.5, which the range 0.2 through 0.7 calls day
- [x] 1.2 Add `GameTimeOfDay::sun_elevation()` returning `(self.normalized_time * std::f32::consts::TAU).sin()`, and make `is_daytime()` return `self.sun_elevation() > 0.0`, in place of the range check
  - Verification: `$ cargo test --test engine_tests` passes
- [x] 1.3 Add a `#[cfg(test)] mod tests` to `src/engine/resources/resource_plugin.rs` with a test that builds an `App` of `MinimalPlugins`, inserts `GameTimeOfDay { current_time: 90.0, day_length_seconds: 120.0, normalized_time: 0.75 }` and the default `EnvironmentSettings`, adds `advance_time_of_day` to `Update`, calls `app.update()` once and asserts that `ambient_light` is `Vec3::splat(0.28)` within 1e-6
  - Verification: `$ cargo test --lib` passes

## 2. Frame-rate independent tile drift

Kind: behavior.

- [x] 2.1 Make `update_tile_conditions` `pub` in `src/game/map.rs`, like `tile_hash` and `select_landscape_feature`, and add `test_tile_conditions_ignore_frame_rate` to `tests/engine_tests.rs`: an `App` of `MinimalPlugins` holding one `DynamicTile { moisture: 0.5, temperature: 20.0, ..default() }`, a `GameTimeOfDay { current_time: 30.0, day_length_seconds: 120.0, normalized_time: 0.25 }`, `update_tile_conditions` on `Update`, and two runs, one of `TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(1.0 / 30.0))` with 1 + 30 updates and one of `1.0 / 120.0` with 1 + 120 updates, each run ending at moisture 0.44 and temperature 20.6 within 1e-3
  - Verification: `$ cargo test --test engine_tests` reports the new test failing, the 30 Hz run at 0.47 and 20.3 and the 120 Hz run at 0.38 and 21.2
- [x] 2.2 Multiply the moisture and temperature steps of `update_tile_conditions` by `time.delta_secs()`, with the rates 0.06 per second and 0.6 °C per second, keeping the clamps `min(1.0)` and `max(0.1)` for moisture and `min(35.0)` and `max(5.0)` for temperature
  - Verification: `$ cargo test --test engine_tests` passes
- [x] 2.3 Add `test_tile_conditions_keep_clamps` to `tests/engine_tests.rs`: a clock at normalized time 0.75, one `DynamicTile { moisture: 0.999, temperature: 5.0, ..default() }`, and 1 + 30 updates of `TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(1.0 / 30.0))`, ending at moisture 1.0 and temperature 5.0
  - Verification: `$ cargo test --test engine_tests` passes

## 3. Comments that match the time mapping

Kind: documents.

- [x] 3.1 Change the comment of the default of `src/engine/resources/resource_plugin.rs:21` from `// Start around morning` to `// Start at noon`, which is the 0.25 of the doc comment on line 14
  - Verification: `$ git grep -n 'Start at noon' src/engine/resources/resource_plugin.rs` prints line 21, and `$ git grep -ni 'morning' src tests` prints nothing
- [x] 3.2 Correct the three comments of `test_diurnal_cycle_day_night_transition` in `tests/engine_tests.rs`: 0.0 is dawn and not yet day, 0.35 is afternoon, and 0.85 lies between midnight and dawn
  - Verification: `$ git grep -n 'afternoon\|between midnight and dawn\|not yet day' tests/engine_tests.rs` prints the three lines, and `$ cargo test --test engine_tests` passes

## 4. Full checks

Kind: checks.

- [x] 4.1 Run the format, lint and test commands of the repository over the change
  - Verification: `$ cargo fmt --all -- --check && cargo clippy --all-targets --all-features -- -D warnings && cargo test` exits 0
- [x] 4.2 Build the WebAssembly target as the job "WebAssembly Build (wasm32)" does
  - Verification: `$ cargo check --target wasm32-unknown-unknown --features wasm && cargo build --release --target wasm32-unknown-unknown --features wasm` exits 0

## Workflow follow-up

- The split of `assets/shaders/tile_dynamic.wgsl` stays as it is: #11 deletes the file when a material loads it or the file goes.
- Archive the change with `devops openspec archive 6-fix-day-night-definitions-and-frame` in the last commit of the pull request, as rule 1 of `AGENTS.md` asks.
- Pending an agent: after the merge, run `cargo test` on `main` and post one comment with its result, and a second agent compares that comment with the acceptance criteria of #6.
