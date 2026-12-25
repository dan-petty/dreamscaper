# Design

## Decisions

- **All units steer by the positions at the start of the update**, as the shader does with its input buffer. The order of the units has no effect on the separation. An arrival counts at once, so two units never take one point in one update.
- **An order to a point inside the avoidance radius of a standing unit ends beside it.** The separation push is at least as strong as the pull of the target anywhere inside the default radius, so the unit can never get closer, and its order would never end. This occurs in the game: the patrol sweep of the Explorer passes the Scout at less than 0.2 tiles. The unit stops where it is: a step to the edge of the radius would skip the separation.
- **Each unit is compared with each other unit**, as in the shader.

## Rejected alternatives

- **Push standing units away.** #13 asks that moving units keep away from units that stand still.
- **Leave out the rule for standing units.** The Explorer glides through the Scout, because each new waypoint lies within the arrival distance, and any other order to such a point never ends.
- **A spatial index, or the GPU dispatch.** #13 defers both until 1,000 units take more than 2 ms per update.

## Risks / Trade-offs

- **Several units with one target do not all arrive.** Moving units settle around the target and keep their order, because only a standing unit ends the order of another one. Several standing units around a target can also keep a unit away from the point where its order ends: between two of them, 1 tile apart, it stops 1.4 tiles from the target, and its order ends within 1.1 tiles. The mean distance of 64 units is less than 4 tiles, as #13 asks. #12 gives several selected units one target, so it decides when such an order ends.
- **A unit that meets a standing unit exactly head-on stops in front of it.** The push and the pull are opposite, as in the shader. Obstacle avoidance is a planned system.
