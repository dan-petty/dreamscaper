# Dreamscaper Architecture

`dreamscaper` is an early prototype of an isometric real-time strategy (RTS) game in Rust with the [Bevy](https://bevyengine.org/) engine. The first sections describe what exists. [Planned Systems](#planned-systems) lists what comes next.

```
                                    +--------------------+
                                    |    src/main.rs     |
                                    +---------+----------+
                                              |
                     +------------------------+-----------------------+
                     |                                                |
          +----------v-----------+                         +----------v----------+
          | dreamscaper::engine  |                         |  dreamscaper::game  |
          +----------+-----------+                         +----------+----------+
                     |                                                |
   +--------+--------+--------+--------+                    +---------+---------+
   |        |                 |        |                    |         |         |
+--v--+  +--v---+          +--v---+ +--v---+             +--v---+  +--v---+  +--v--+
|Renderer| | AI |          | Res  | | ECS  |             | Map  |  | Unit |  | UI  |
+-----+  +------+          +------+ +------+             +------+  +------+  +-----+
```

## Layer Responsibilities

### 1. Engine Layer (`dreamscaper::engine`)
Holds the code that another isometric game can use again. It does not import the game layer.
- **Renderer (`engine::renderer`)**:
  - 2:1 projection math from grid positions to isometric screen positions and back.
  - A system that writes the screen position and the draw depth of each entity to its `Transform`.
  - A 2D camera that follows the Explorer while `CameraFollow` is on.
  - `tile_at`, which finds the tile that is drawn at a point.
  - `VisualsPlugin`, which gives tiles, units and landscape features their meshes and colors, and tints the tiles with the ambient light. Only the window adds it.
- **AI (`engine::ai`)**:
  - A CPU system that moves each unit to its target at its own speed, in parts of a tile, and keeps units apart.
- **Resources (`engine::resources`)**:
  - Day clock (`GameTimeOfDay`).
  - Environment settings (`EnvironmentSettings`) with an ambient light value that follows the day clock.
  - Terrain generation parameters (`TerrainConfig`), read from `assets/data/terrain_config.json` at compile time.
- **ECS Infrastructure (`engine::ecs`)**:
  - Base components: `GridPosition`, `ContinuousPosition`, `IsometricCoordinates`, `Unit`, `DynamicTile`, `Selectable`.

### 2. Game Layer (`dreamscaper::game`)
Holds the rules and the content of the game.
- **Map System (`game::map`)**:
  - Terrain generation with elevation and tile types.
  - A wave that forms the terrain outward from the Explorer and places landscape features.
  - Tile moisture and temperature that follow the day clock.
- **Unit System (`game::unit`)**:
  - Spawns the Explorer and a Scout.
  - Gives the Explorer its next patrol target when it has none.
  - Gives each unit the elevation of the tile in its cell.
- **Input System (`game::input`)**:
  - `PlayerInputPlugin`, which pans and zooms the camera, selects units and gives move orders. Only the window adds it.
- **UI System (`game::ui`)**:
  - A text status with the time of day, the position of the Explorer and the terrain progress.

## Build Targets
- **Desktop (Linux, macOS, Windows)**: CI builds each target. Bevy selects Vulkan, Metal or DirectX 12. The window shows the map, the units and the text status.
- **WebAssembly (`wasm32-unknown-unknown`)**: CI builds the browser target with the `wasm` feature, which selects WebGL2.
- **Headless**: `--headless` runs the simulation without a window.

## Planned Systems
- **AI**: flocking, obstacle avoidance and flow fields, with steering in a GPU compute shader. A draft is in `assets/shaders/ai_compute.wgsl`.
- **Resources**: seasons and weather.
- **Units**: worker and combat units, and orders to gather, patrol and attack.
- **UI**: a drawn selection box, statistics of the selected unit, and minimap.
- **Mobile**: Android and iOS apps.
