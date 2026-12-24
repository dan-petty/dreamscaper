# Design

## Decisions

- **`ContinuousPosition { value: Vec2 }` is the source of truth, and `GridPosition` is the floor of it.** The cell is the one that contains the point, and it is written only on a change, so change detection stays quiet.
- **Arrival puts the unit exactly on the target.** A unit that stops up to 0.1 tiles short of an integer target stands in the cell before it. The arrival distance is the larger of 0.1 tiles and one step, so a unit does not swing around its target at a low frame rate.
- **All units steer by the positions at the start of the update**, as the shader does with its input buffer. The order of the units has no effect on the separation. An arrival counts at once, so two units never take one point in one update.
- **An order to a point inside the avoidance radius of a standing unit ends beside it.** The separation push is at least as strong as the pull of the target anywhere inside the default radius, so the unit can never get closer, and its order would never end. This occurs in the game: the patrol sweep of the Explorer passes the Scout at less than 0.2 tiles. The unit stops where it is: a step to the edge of the radius would skip the separation.
- **The patrol runs before the steering, and the transforms after it.** All three touch the same components. Without an order, a unit could appear one update late, at random.

## Rejected alternatives

- **Round to the nearest cell.** The cell would change in the middle between two cell origins, and not at the cell boundary.
- **`Transform` as the source of truth.** It ties the simulation to the renderer.
- **`GpuSimConfig.max_speed` for all units.** It ignores the speed of each unit.
- **Push standing units away.** #13 asks that moving units keep away from units that stand still.
- **Leave out the rule for standing units.** The Explorer glides through the Scout, because each new waypoint lies within the arrival distance, and any other order to such a point never ends.
- **A spatial index, or the GPU dispatch.** #13 defers both until 1,000 units take more than 2 ms per update.

## Risks / Trade-offs

- **Several moving units with one target do not all arrive.** They settle around the target and keep their order, because only a standing unit ends the order of another one. The mean distance of 64 units is less than 4 tiles, as #13 asks. #12 gives several selected units one target, so it decides when such an order ends.
- **A unit that meets a standing unit exactly head-on stops in front of it.** The push and the pull are opposite, as in the shader. Obstacle avoidance is a planned system.
