# Design

## Decisions

- **`ContinuousPosition { value: Vec2 }` is the source of truth, and `GridPosition` is the floor of it.** The cell is the one that contains the point, and it is written only on a change, so change detection stays quiet.
- **Arrival puts the unit exactly on the target.** A unit that stops up to 0.1 tiles short of an integer target stands in the cell before it. The arrival distance is the larger of 0.1 tiles and one step, so a unit does not swing around its target at a low frame rate.
- **The patrol runs before the steering, and the transforms after it.** All three touch the same components. Without an order, a unit could appear one update late, at random.

## Rejected alternatives

- **Round to the nearest cell.** The cell would change in the middle between two cell origins, and not at the cell boundary.
- **`Transform` as the source of truth.** It ties the simulation to the renderer.
- **`GpuSimConfig.max_speed` for all units.** It ignores the speed of each unit.
- **A test that searches the source for `sync_agent_destinations`.** It checks words and not behavior. A command proves the deletion.
