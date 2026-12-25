# Design

## Decisions

- **The origin of a cell is the bottom corner of its diamond.** `GridPosition` is the floor of `ContinuousPosition`, so a cell covers the positions from its origin up to the next cell. The diamond covers the same area on the screen, and `isometric_to_grid` gives the drawn cell. Features stand in the middle of the cell, as before.
- **Units and features have one common depth above the ground, `STANDING_DEPTH` = 0.1.** Their row then decides which one is in front. The value is more than the depth of the two rows of a cell, so a unit stays above its tile in each part of the cell.
- **A unit takes the elevation of the tile in its cell.** The system runs after the steering and the terrain wave, and before the transforms, so a unit is never under rising ground.
- **The systems select entities that have no `Mesh2d`.** This finds the features that the terrain wave adds later, and needs no order against the systems that spawn them.
- **The gap of two pixels between the tiles shows the clear color.** Tiles of one type next to each other stay visible as diamonds.

## Rejected alternatives

- **A feature depth of 0.5 above its tile, as before the change.** A feature then covers a unit that walks in front of it. The draw order test shows this.
- **A camera at depth 1000 with a larger `far` value.** It changes two values where one is enough, and depth 0 is the default place of a 2D camera in Bevy.
- **One material for each tile.** 1,024 materials show no more than six do, because the tint is the same for each tile of a type.
- **A `Material2d` with the draft shader.** It must be written again to fit the bindings of Bevy. A flat color needs no shader.
- **`bevy_ecs_tilemap`.** It adds a dependency for batching that 1,024 tiles do not need.
- **A check for render resources in each system.** One plugin that only the window adds is one place for the same decision.
