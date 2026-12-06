# diurnal-cycle Specification

## Purpose

The day/night clock of the game, the ambient light that follows the sun, and the tile moisture and temperature drift that the clock drives.

## Requirements

### Requirement: Day follows the sun elevation

`GameTimeOfDay` SHALL expose `sun_elevation()` as `sin(normalized_time · 2π)` and `is_daytime()` SHALL return true exactly when `sun_elevation()` is greater than zero.

#### Scenario: Day and night at the clock boundaries

- **WHEN** `is_daytime()` is called at normalized times 0.0, 0.1, 0.25, 0.45, 0.5, 0.55 and 0.75
- **THEN** it returns false, true, true, true, false, false and false, and `cargo test --test engine_tests` passes

### Requirement: Ambient light follows the sun with a night floor

`advance_time_of_day` SHALL take its sun factor from `sun_elevation().max(0.1)`, so that the factor never falls below the floor 0.1 and the ambient light never falls below 0.28.

#### Scenario: Night holds the light floor

- **WHEN** a test runs `advance_time_of_day` once in an `App` whose clock is at normalized time 0.75
- **THEN** `EnvironmentSettings::ambient_light` is `Vec3::splat(0.28)` within 1e-6, the floor 0.1 of the sun curve, and `cargo test --lib` passes

### Requirement: Tile drift runs in real seconds

`update_tile_conditions` SHALL change tile moisture by 0.06 per second and tile temperature by 0.6 °C per second, multiplied by the delta of the frame, so that the drift is the same at any frame rate.

#### Scenario: 30 Hz and 120 Hz drift alike

- **WHEN** a test runs `update_tile_conditions` over 1 s of deltas of 1/30 s and again over 1 s of deltas of 1/120 s, from a clock at normalized time 0.25 and one tile at moisture 0.5 and 20.0 °C
- **THEN** both runs end at moisture 0.44 and temperature 20.6 °C within 1e-3, and `cargo test --test engine_tests` passes

### Requirement: Tile drift keeps its clamps

`update_tile_conditions` SHALL clamp moisture to 0.1 through 1.0 and temperature to 5.0 through 35.0 °C after each change.

#### Scenario: A wet tile at night stops at full moisture

- **WHEN** a test runs `update_tile_conditions` at normalized time 0.75 with a tile at moisture 0.999 and temperature 5.0 °C for 1 s
- **THEN** the tile ends at moisture 1.0 and temperature 5.0 °C, and `cargo test --test engine_tests` passes

### Requirement: The tile drift is callable from the integration tests

`update_tile_conditions` SHALL be public in `dreamscaper::game::map`, like `tile_hash` and `select_landscape_feature`.

#### Scenario: The integration test adds the system

- **WHEN** `tests/engine_tests.rs` imports `update_tile_conditions` from `dreamscaper::game::map` and adds it to an `App` of `MinimalPlugins`
- **THEN** the test crate compiles and `cargo test --test engine_tests` passes
