# Dreamscaper Engine API Reference

## Reusable Plugins

### `EnginePlugin`
Root plugin registering all core engine subsystems.

```rust
use bevy::prelude::*;
use dreamscaper::engine::EnginePlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(EnginePlugin)
        .run();
}
```

### Subsystems

#### `RendererPlugin`
- **Resources**:
  - `IsometricCamera`: Tile size of the projection and start offset of the camera. No system reads its `size` and `zoom` fields yet.
- **Components**:
  - `IsometricCoordinates`: Stores the isometric screen position (`screen_x`, `screen_y`) and the draw `depth`.
- **Mathematical Functions**:
  - `grid_to_isometric(grid_x: f32, grid_y: f32, elevation: f32, tile_w: f32, tile_h: f32) -> Vec2`
  - `isometric_to_grid(screen_x: f32, screen_y: f32, tile_w: f32, tile_h: f32) -> Vec2`
  - `ground_depth(position: Vec2, elevation: i32) -> f32`: Draw depth of the ground. Units and landscape features are `STANDING_DEPTH` above it.
- **Systems**:
  - `update_isometric_transforms`: Writes the screen position and the draw depth of each entity to its `Transform`.

#### `VisualsPlugin`
`EnginePlugin` does not add this plugin. Add it after `EnginePlugin`, and only to an app that draws: it needs the assets `Mesh` and `ColorMaterial`, which `DefaultPlugins` has and `MinimalPlugins` does not.
- Gives each entity with `DynamicTile`, `Unit` or `LandscapeFeature` a `Mesh2d` and a `MeshMaterial2d<ColorMaterial>`.
- Multiplies the color of each tile type by `EnvironmentSettings.ambient_light` on each update.
- **Functions**:
  - `tile_base_color(tile_type: TileType) -> Color`: Color of a tile type at noon.

#### `AiPlugin`
- **Resources**:
  - `GpuSimConfig`: Steering parameters. The steering system reads `max_speed`, the speed of an entity that has no `Unit`, and `avoidance_radius`, the distance in tiles that units keep from each other. No system reads `agent_count` and `enabled` yet.
- **Components**:
  - `ContinuousPosition`: Position of a moving entity in tiles. The steering system moves only entities that have it, and `GridPosition` holds the cell that contains it.
- **Systems**:
  - `dispatch_ai_compute`: Moves each unit on the CPU toward its `TargetDestination` at `Unit.speed`, and away from the units inside `avoidance_radius`. On arrival it clears the target. An order to a point inside the `avoidance_radius` of one standing unit ends beside that unit. Several standing units around the point can keep a unit farther away, and its order then stays open.

#### `ResourcePlugin`
- **Resources**:
  - `GameTimeOfDay`: Day clock with the day length and the normalized time of day, from 0.0 at dawn up to 1.0 at the next dawn. `sun_elevation()` and `is_daytime()` read it.
  - `EnvironmentSettings`: Ambient light, which follows the day clock and tints the tiles, and base values for moisture and temperature. No system reads the two base values yet.
  - `TerrainConfig`: Terrain generation parameters, parsed from `assets/data/terrain_config.json` at compile time.
