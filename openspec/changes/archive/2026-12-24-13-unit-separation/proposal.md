# Proposal: #13

## Why

The CPU steering moves each unit straight to its target, so units with one target end on one point (#13). The separation term exists only in `assets/shaders/ai_compute.wgsl`, which no code loads. The browser build uses WebGL2, which has no compute shaders, so it always needs a complete CPU path.

## What Changes

- `dispatch_ai_compute` adds the separation term of the shader, with its weight of 1.5, for each other unit closer than `GpuSimConfig.avoidance_radius`, and clamps the velocity to the speed of the unit.
- An order to a point inside the avoidance radius of a standing unit ends beside it.
- `README.md` and `docs/api.md` describe the separation as existing behavior.
- The change shares one pull request with #3, whose continuous position it uses, and with #7.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `unit-movement`: units keep apart, and an order to a taken point ends beside it.

## Impact

- `src/engine/ai/ai_plugin.rs`, `tests/integration_tests.rs`.
- `GpuSimConfig.avoidance_radius` takes effect. The change adds no other setting.

## Feasibility

- With 64 units, the smallest distance after 600 updates is 0.39 tiles at a radius of 1.0, and 0.44 at the default of 1.5. The mean distance to the target is 2.5 and 3.3 tiles. At a radius of 0.0 the units stand on one point.
- `cargo check --target wasm32-unknown-unknown --features wasm` passes.

## Existing Tool Considered

The alternatives check of 2026-12-07 in the issue found only generic flocking crates. None fits `dispatch_ai_compute` in place. The change builds about 30 lines, at a cost of about 10k tokens to build, keep and fix. It deletes no internal code.
