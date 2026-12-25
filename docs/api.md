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
  - `IsometricCamera`: Tile size of the projection, and start offset and zoom of the camera. No system reads its `size` field yet.
  - `CameraFollow`: Whether the camera follows the Explorer. It is on at the start.
- **Components**:
  - `IsometricCoordinates`: Stores the isometric screen position (`screen_x`, `screen_y`) and the draw `depth`.
- **Mathematical Functions**:
  - `grid_to_isometric(grid_x: f32, grid_y: f32, elevation: f32, tile_w: f32, tile_h: f32) -> Vec2`
  - `isometric_to_grid(screen_x: f32, screen_y: f32, tile_w: f32, tile_h: f32) -> Vec2`
  - `ground_depth(position: Vec2, elevation: i32) -> f32`: Draw depth of the ground. Units and landscape features are `STANDING_DEPTH` above it.
  - `tile_at(point: Vec2, tiles: impl IntoIterator<Item = GridPosition>, tile_w: f32, tile_h: f32) -> Option<GridPosition>`: Tile that is drawn at a point of the world, with its elevation.
- **Systems**:
  - `update_isometric_transforms`: Writes the screen position and the draw depth of each entity to its `Transform`.

#### `VisualsPlugin`
`EnginePlugin` does not add this plugin. Add it after `EnginePlugin`, and only to an app that draws: it needs the assets `Mesh` and `ColorMaterial`, which `DefaultPlugins` has and `MinimalPlugins` does not.
- Gives each entity with `DynamicTile`, `Unit` or `LandscapeFeature` a `Mesh2d` and a `MeshMaterial2d<ColorMaterial>`.
- Multiplies the color of each tile type by `EnvironmentSettings.ambient_light`.
- Gives each unit a child with `SelectionMarker`, which is visible while `Selectable.selected` is true.
- **Functions**:
  - `tile_base_color(tile_type: TileType) -> Color`: Color of a tile type at noon.

#### `PlayerInputPlugin`
`EnginePlugin` does not add this plugin. Add it after `EnginePlugin`, together with `MeshPickingPlugin` of Bevy, and only to an app with a window. It is in `src/game/input.rs`.
- Pans and zooms the camera, and sets `CameraFollow` to false on a pan and to true on `C`.
- Selects units with a left click or a left drag, and gives the selected units of `PLAYER_TEAM` a `TargetDestination` on a right click.
- **Functions**:
  - `is_drag(distance: Vec2) -> bool`: True for a drag of 4 logical pixels or more. A shorter one is a click.
  - `is_in_box(unit: &Unit, position: Vec2, area: Rect) -> bool`: True for a unit of the player at a position inside the area.
  - `move_target(unit: &Unit, selectable: &Selectable, tile: GridPosition) -> Option<Vec2>`: Middle of the tile for a selected unit of the player, and nothing for each other unit.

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
