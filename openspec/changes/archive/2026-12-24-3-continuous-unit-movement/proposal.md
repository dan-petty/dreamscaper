# Proposal: #3

## Why

Units never leave their first grid cell at normal frame rates (#3). `dispatch_ai_compute` rounds each step of 0.1 tiles back to the start cell, never clears the target on arrival, and ignores `Unit.speed`. The patrol of the Explorer sets a new waypoint only when the target is `None`, so it would stop at the first one.

## What Changes

- A new component `ContinuousPosition` holds the position of a moving entity in tiles. `dispatch_ai_compute` moves it at `Unit.speed`, or at `GpuSimConfig.max_speed` for an entity with no `Unit`, and writes `GridPosition` only when the cell changes.
- Arrival puts the unit on its target and clears `TargetDestination.target`, so the patrol continues.
- `update_isometric_transforms` reads the continuous position, and runs after the steering.
- The empty system `sync_agent_destinations` goes.
- `README.md`, `docs/api.md` and `docs/architecture.md` describe movement as existing behavior.
- The change shares one pull request with #7 and #13, which edit the same files.

## Capabilities

### New Capabilities

- `unit-movement`: how units steer to a target, arrive and appear on the screen.

### Modified Capabilities

None.

## Impact

- `src/engine/ai/ai_plugin.rs`, `src/engine/ecs/components.rs`, `src/engine/renderer/renderer_plugin.rs`, `src/game/unit.rs`, `tests/integration_tests.rs`.
- New public API: `ContinuousPosition` and `dispatch_ai_compute`. An entity needs `ContinuousPosition` to be steered.
- The terrain wave follows the Explorer, which now moves.

## Feasibility

- The movement tests fail on the code of `main` with only the new component added: the Scout stays in its start cell for 120 updates of 1/60 s.
- `bevy_time` 0.20.1 gives the first update a delta of zero, so each test counts its updates after one warm-up update.

## Existing Tool Considered

The alternatives check of 2026-12-12 in the issue found only tilemap and physics crates. None moves the units in the ECS systems of this project. The change costs about 10k tokens to build, keep and fix. It deletes `sync_agent_destinations` and the rounding step.
