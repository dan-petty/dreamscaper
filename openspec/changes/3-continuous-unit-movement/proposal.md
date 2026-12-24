# Proposal: #3, #7, #13

## Why

Units never leave their first grid cell at normal frame rates. `dispatch_ai_compute` rounds each step of 0.1 tiles back to the start cell, never clears the target on arrival, and ignores `Unit.speed` (#3). Once units move, units with one target end on one point, because the CPU steering has no separation (#13). The integration tests cannot show either defect: they run on the wall clock, and the terrain test counts the center tile, which starts `Detailed`, so it passes with no wave at all (#7).

The three items edit the same files, and each later one needs the one before it.

## What Changes

- The integration tests build their app through one helper that moves the clock by 1/60 s on each update. The terrain test checks tiles other than the center, and tiles beyond the reach of the wave.
- A new component `ContinuousPosition` holds the position of a moving entity in tiles. `dispatch_ai_compute` moves it at `Unit.speed`, or at `GpuSimConfig.max_speed` for an entity with no `Unit`, and writes `GridPosition` only when the cell changes.
- Arrival puts the unit on its target and clears `TargetDestination.target`, so the patrol of the Explorer continues.
- The steering adds the separation term of `assets/shaders/ai_compute.wgsl` with its weight of 1.5 inside `GpuSimConfig.avoidance_radius`, and clamps the velocity to the speed of the unit.
- An order to a point inside the avoidance radius of a standing unit ends beside it.
- `update_isometric_transforms` reads the continuous position, and runs after the steering.
- The empty system `sync_agent_destinations` goes.
- `README.md`, `docs/api.md` and `docs/architecture.md` describe movement and separation as existing behavior.
- The change fits one pull request.

## Capabilities

### New Capabilities

- `unit-movement`: how units steer to a target, keep apart, arrive and appear on the screen.

### Modified Capabilities

None. The terrain test changes no behavior, so it has no spec delta.

## Impact

- `src/engine/ai/ai_plugin.rs`, `src/engine/ecs/components.rs`, `src/engine/renderer/renderer_plugin.rs`, `src/game/unit.rs`, `tests/integration_tests.rs`.
- New public API: `ContinuousPosition` and `dispatch_ai_compute`. An entity needs `ContinuousPosition` to be steered.
- The terrain wave follows the Explorer, which now moves.

## Feasibility

- The movement tests fail on the code of `main` with only the new component added: the Scout stays in its start cell for 120 updates of 1/60 s.
- The terrain test fails when `progressive_terrain_genesis_system` is not registered.
- `bevy_time` 0.20.1 gives the first update a delta of zero, so each test counts its updates after one warm-up update.

## Existing Tool Considered

`TimeUpdateStrategy::ManualDuration` of `bevy_time` covers the fixed test clock. The alternatives checks of #3 (2026-12-12) and #13 (2026-12-07) found no maintained library that covers steering in the ECS systems of this project: the crates found are generic flocking, tilemap and physics crates. The change builds about 50 lines of steering, at a cost of about 20k tokens to build, keep and fix. It deletes `sync_agent_destinations` and the rounding step.
