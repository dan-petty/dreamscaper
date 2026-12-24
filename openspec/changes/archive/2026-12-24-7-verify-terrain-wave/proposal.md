# Proposal: #7

## Why

The terrain genesis test cannot fail (#7). It counts the tiles that are forming or finished after 10 updates, and the center tile starts `Detailed`, so the count is 1 with no wave at all. The integration tests also run on the wall clock, so the reach of the wave depends on the speed of the machine.

## What Changes

- Each integration test builds its app through one helper that moves the clock by 1/60 s on each update.
- The terrain test checks that a tile other than the center is active, and that each tile beyond the reach of the wave is `Latent`.
- The change edits tests only and alters no behavior. It sets `skip_specs: true`.
- The change shares one pull request with #3 and #13, whose tests use the same helper.

## Impact

- `tests/integration_tests.rs`.

## Feasibility

- `src/game/map.rs` spawns the center tile as `Detailed` and each other tile as `Latent`.
- `bevy_time` 0.20.1 gives the first update a delta of zero, so the test reads the elapsed time from `TerrainExpansionWave`.
- The new test fails when `progressive_terrain_genesis_system` is not registered in `MapPlugin`. Ten consecutive runs give the same result.

## Existing Tool Considered

`TimeUpdateStrategy::ManualDuration` of `bevy_time` covers the fixed test clock. The change adds no timing code and deletes the assertion that cannot fail.
