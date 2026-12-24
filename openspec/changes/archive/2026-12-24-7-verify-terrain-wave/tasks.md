# Tasks

## 1. Fixed clock and wave assertions

Kind: test-only edits. Changes: `tests/integration_tests.rs`.

- [x] 1.1 Build each app of the integration tests through one helper with `TimeUpdateStrategy::ManualDuration` of 1/60 s
  - Verification: `$ grep -c 'App::new()' tests/integration_tests.rs` prints 1
- [x] 1.2 Check that a tile other than the center is active, and that each tile beyond the wave is `Latent`
  - Verification: `$ cargo test --test integration_tests genesis` passes, and fails when `progressive_terrain_genesis_system` is not registered in `src/game/map.rs`
