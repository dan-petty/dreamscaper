# Design

## Context

See `proposal.md` - Why. Three boundaries describe day and night today:

- The doc comment `resource_plugin.rs:14` and the light curve `resource_plugin.rs:165-168`, `sin(t · 2π).max(0.1)`, put day in the first half of the cycle.
- `is_daytime()` (`resource_plugin.rs:29-31`) returns true for 0.2 through 0.7.
- `assets/shaders/tile_dynamic.wgsl:49-52` calls anything below 0.25 or above 0.75 night and anything above 0.65 golden hour. `git grep -n tile_dynamic` finds no loader.

`update_tile_conditions` (`map.rs:205-219`) branches on `is_daytime()` and moves each tile by 0.001 moisture and 0.01 °C per frame. Its schedule is `Update` (`map.rs:18-21`). `src/game/ui.rs:73-77` prints "Day" or "Night" from the same predicate. `bevy` is 0.20.1 (`Cargo.toml:13`), so the test tool is `bevy_time`'s `TimeUpdateStrategy`.

## Goals / Non-Goals

**Goals:**

- One sun curve answers both "is it day" and "how bright is it".
- The drift of a tile depends on elapsed real seconds, not on the number of frames.
- A test proves each of the two, offline, with no window.

**Non-Goals:**

- The tile shader and its split: #11 deletes `assets/shaders/tile_dynamic.wgsl` when a material loads it, and this change does not wait on #11.
- The schedule of `update_tile_conditions`: it stays in `Update`.
- The start-up time of the clock and the length of the cycle.
- `EnvironmentSettings::ambient_light` values, which stay as they are.

## Decisions

- **`sun_elevation()` is the only definition of the sun.** It returns `(self.normalized_time * std::f32::consts::TAU).sin()`, and `is_daytime()` returns `self.sun_elevation() > 0.0`. In f32 the boundary values are: 0.0 gives `0.0`, 0.1 gives `0.58778525`, 0.25 gives `1.0`, 0.45 gives `0.309017`, 0.5 gives `-8.742278e-08`, 0.55 gives `-0.3090172` and 0.75 gives `-1.0`. So dawn 0.0 and dusk 0.5 are both night and day is the open interval between them, which is what the doc comment says.
  - Rejected: keep the range 0.2 through 0.7. It labels 0.0 through 0.2 night while the sun rises and 0.5 through 0.7 day while the light is at its floor, which is the bug of #6.
  - Rejected: take the split of the shader, below 0.25 or above 0.75 is night. No code loads the shader, #11 deletes the file, and the split contradicts the doc comment.
- **The light curve reads the same method.** `advance_time_of_day` sets `env.ambient_light = Vec3::splat(0.2 + (clock.sun_elevation().max(0.1) * 0.8))`, which yields exactly the values of today from one source. At 0.75 the floor 0.1 gives 0.28.
- **The drift is a rate per second.** Moisture moves by `0.06 * time.delta_secs()` and temperature by `0.6 * time.delta_secs()`, with the clamps of today (`min(1.0)` and `max(0.1)` for moisture, `min(35.0)` and `max(5.0)` for temperature). The rates are the current per-frame steps at 60 Hz: 0.001 × 60 = 0.06 and 0.01 × 60 = 0.6. `Res<Time>` is already a parameter, so the change sits inside the loop.
  - Rejected: keep the per-frame steps. The simulation runs 2.4 times faster at 144 Hz than at 60 Hz.
  - Rejected: move the system to `FixedUpdate`. It also removes the frame-rate effect, but it moves the system to another schedule and makes its drift depend on the fixed step; `delta_secs()` is the smaller change and keeps the schedule.
- **`update_tile_conditions` becomes `pub`.** The integration test adds the system itself, which isolates one tile and one clock. `tile_hash` and `select_landscape_feature` are public for the same reason (`map.rs:43`, `map.rs:49`).
  - Rejected: test through `MapPlugin`. Its `build` adds `generate_map` on `Startup` and `progressive_terrain_genesis_system` on `Update` (`map.rs:15-21`), so the test would spawn the 1024 tiles of the default 32×32 map and let the genesis wave rewrite their components, and no tile would keep the moisture and temperature that the test sets.
- **The light-curve test is a unit test inside `resource_plugin.rs`.** `advance_time_of_day` stays private, and a `#[cfg(test)] mod tests` in the same file builds an `App` of `MinimalPlugins`, inserts `GameTimeOfDay { current_time: 90.0, day_length_seconds: 120.0, normalized_time: 0.75 }`, adds the system to `Update`, calls `app.update()` once and reads `EnvironmentSettings::ambient_light`. The system advances `current_time` before it reads the curve, so the test relies on the zero delta of the first update; a nonzero delta keeps the floor anyway, because the sun sits at its minimum around 0.75.
  - Rejected: make `advance_time_of_day` public for the integration test. It widens the API for a test, and the same file can test the system as it is.
- **The drift test uses `TimeUpdateStrategy::ManualDuration` and one warm-up update.** Each run inserts `TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(1.0 / n))`, calls `app.update()` once with the zero delta that `bevy_time` 0.20.1 gives the first update (`src/real.rs:99-105`), and then calls `app.update()` n times. 30 updates of 1/30 s and 120 updates of 1/120 s both cover exactly 1 s, so both end at moisture 0.5 − 0.06 = 0.44 and temperature 20.0 + 0.6 = 20.6. Without the warm-up update the two runs cover 29/30 s and 119/120 s and the test fails.
  - Rejected: count frames without a time strategy. The default `TimeUpdateStrategy::Automatic` reads the wall clock, so a test could not fix the delta.
- **The tolerance is 1e-3.** In f32, 30 steps of 1/30 s end at 0.43999988 and 20.600014, and 120 steps of 1/120 s at 0.44000077 and 20.599899; the largest difference from the target is 1.0e-4. The per-frame code of today ends at 20.3 °C over 30 updates and 21.2 °C over 120, so 1e-3 still finds a frame-rate effect.
- **The start stays at noon.** `current_time: 30.0` of `day_length_seconds: 120.0` is `normalized_time: 0.25`, and its comment becomes `// Start at noon`. Under the corrected predicate the game starts in daylight, as it does today, because 0.25 is day in both definitions.
  - Rejected: start at 0.125, morning. It changes the state of the first frame and gains nothing.

## Risks / Trade-offs

- **The 0.5 boundary rests on f32 rounding.** `sin(π)` is negative only because the f32 value of `π` exceeds `π` by 8.7e-8. An implementation that computes the curve in f64 makes 0.5 positive and fails the test at 0.5. Mitigation: the spec fixes `sin(normalized_time · 2π)` in the type of the field, and the test names 0.5 explicitly.
- **Players see different tile behavior.** Tiles dry from 0.0 to 0.5 and condense from 0.5 to 1.0, where they dried until 0.7 before. That is the intent of #6, and `docs/design.md:10` already describes moisture accumulating at dusk and night.
- **The drift changes for a frame rate other than 60 Hz.** A player at 30 Hz sees twice the drift of today and one at 144 Hz 2.4 times less, because the rates fix the speed that 60 Hz has today. Keeping another speed would change what a 60 Hz player sees, which the issue rejects.
- **The test depends on a `bevy_time` detail.** If a later Bevy release gives the first update a nonzero delta, the drift test drifts for more than 1 s. Mitigation: the test states the warm-up update in a comment next to the loop, so a failure points at the cause.

## Open Questions

- Whether `TimeUpdateStrategy` is reachable as `bevy::time::TimeUpdateStrategy` or through `bevy::prelude` in bevy 0.20.1. The host of this change has no Rust toolchain, so the import path was not compiled here. The implement step takes the path that the compiler accepts; the spec, the approach and the tasks do not change with it.
