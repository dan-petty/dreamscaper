# Tasks

## 1. Continuous movement

Kind: behavior.

- [x] 1.1 Add the tests of the target cell, the patrol, the speed, the cell boundary, the long step and the transform
  - Verification: `$ cargo test --test integration_tests` reports these tests failing on the rounding step
- [x] 1.2 Add `ContinuousPosition`, move it in `dispatch_ai_compute` at the speed of the unit, and clear the target on arrival
  - Verification: `$ cargo test --test integration_tests` passes
- [x] 1.3 Read the continuous position in `update_isometric_transforms`
  - Verification: `$ cargo test --test integration_tests transform` passes

## 2. The empty system

Kind: deletion. Changes: `src/engine/ai/ai_plugin.rs`.

- [x] 2.1 Delete `sync_agent_destinations`
  - Verification: `$ git grep -n sync_agent_destinations -- src` prints no line

## 3. Documents

Kind: documents. Changes: `README.md`, `docs/api.md`, `docs/architecture.md`.

- [x] 3.1 Describe movement as existing behavior
  - Verification: `$ git grep -n 'issues/3)' -- README.md docs` prints no line
