# Tasks

## 1. Fixed clock and wave assertions (#7)

Kind: test-only edits. Changes: `tests/integration_tests.rs`.

- [x] 1.1 Build each app of the integration tests through one helper with `TimeUpdateStrategy::ManualDuration` of 1/60 s
  - Verification: `$ grep -c 'App::new()' tests/integration_tests.rs` prints 1
- [x] 1.2 Check that a tile other than the center is active, and that each tile beyond the wave is `Latent`
  - Verification: `$ cargo test --test integration_tests genesis` passes, and fails when `progressive_terrain_genesis_system` is not registered in `src/game/map.rs`

## 2. Continuous movement (#3)

Kind: behavior.

- [x] 2.1 Add the tests of the target cell, the patrol, the speed, the cell boundary, the long step and the transform
  - Verification: `$ cargo test --test integration_tests` reports these tests failing on the rounding step
- [x] 2.2 Add `ContinuousPosition`, move it in `dispatch_ai_compute` at the speed of the unit, clear the target on arrival, and delete `sync_agent_destinations`
  - Verification: `$ cargo test --test integration_tests` passes, and `$ git grep -n sync_agent_destinations -- src` prints no line
- [x] 2.3 Read the continuous position in `update_isometric_transforms`
  - Verification: `$ cargo test --test integration_tests transform` passes

## 3. Unit separation (#13)

Kind: behavior.

- [x] 3.1 Add the tests of separation, of the 64 units and of an order to a taken point
  - Verification: `$ cargo test --test integration_tests` reports these tests failing with no separation term
- [x] 3.2 Add the separation term and the rule for a taken point to `dispatch_ai_compute`
  - Verification: `$ cargo test --test integration_tests` passes

## 4. Documents

Kind: documents. Changes: `README.md`, `docs/api.md`, `docs/architecture.md`.

- [x] 4.1 Describe movement and separation as existing behavior
  - Verification: `$ git grep -n -E 'issues/(3|13)\)' -- README.md docs` prints no line
