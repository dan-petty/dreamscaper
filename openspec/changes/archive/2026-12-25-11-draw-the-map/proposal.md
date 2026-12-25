# Proposal: #11

## Why

The window shows only the text status (#11). Tiles, units and landscape features have a `Transform` but no mesh, sprite or material. The day clock computes `EnvironmentSettings.ambient_light` on each frame, and no code reads it. The draft shader `tile_dynamic.wgsl` is never loaded, and its bindings do not fit the 2D meshes of Bevy.

## What Changes

- A new plugin `VisualsPlugin` gives each tile, unit and landscape feature a `Mesh2d` and a `ColorMaterial`. All tiles share one diamond mesh, and each tile type has one material.
- On each frame the plugin multiplies the color of each tile type by the ambient light, so the tiles darken at night.
- `main` adds the plugin only for the window. The headless mode and the other tests need no render resources.
- The camera is at depth 0. At depth 1000 it did not see the tiles with a depth below zero, which are most of the map.
- A unit takes the elevation of the tile in its cell, and it is drawn above that tile. Units and landscape features have one common depth above the ground, so the one closer to the viewer is in front.
- `tile_dynamic.wgsl` and the empty system `tile_update_system` go.
- `README.md`, `docs/api.md` and `docs/architecture.md` describe the drawn map as existing behavior.

## Capabilities

### New Capabilities

- `map-visuals`: what the window draws for each tile, unit and landscape feature, the tint of the tiles, and the draw order.

### Modified Capabilities

None.

## Impact

- `src/engine/renderer/`, `src/game/map.rs`, `src/game/unit.rs`, `src/main.rs`, `tests/visuals_tests.rs`.
- New public API: `VisualsPlugin`, `tile_base_color`, `ground_depth` and `STANDING_DEPTH`. `update_isometric_transforms` and `progressive_terrain_genesis_system` become public, so that other systems can run before or after them.
- The headless mode also gives each unit the elevation of its tile.
- The change fits in one pull request.

## Feasibility

- `bevy_sprite_render` 0.20.1 has `ColorMaterial`, and `bevy_mesh` 0.20.1 builds meshes of the 2D shapes that the change uses. Both come with the default features of the `bevy` dependency.
- `OrthographicProjection::default_2d` of `bevy_camera` 0.20.1 sees from 1000 units in front of the camera to 1000 units behind it. A camera at depth 1000 sees the depths 0 to 2000. The depths of the tiles start at -0.62.
- The tests of the elevation, the draw order and the camera fail on the code before the change.

## Existing Tool Considered

Bevy covers the meshes, the materials and the draw order, and it is already a dependency. The alternatives check of 2026-12-12 in the issue also found `bevy_ecs_tilemap`: its batching is not necessary for 1,024 tiles. The glue code costs about 15k tokens to build, keep and fix. The change deletes `tile_dynamic.wgsl` and `tile_update_system`.
