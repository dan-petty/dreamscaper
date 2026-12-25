# Proposal: #12

## Why

No code reads input (#12). The camera follows the Explorer on each frame, so nobody can look at another part of the map. `Selectable.selected` is set at the start and never changes, and the system for orders is empty.

## What Changes

- A new plugin `PlayerInputPlugin` gives the window its controls: WASD or a middle-mouse drag pans, the wheel or `=`/`-` zooms, and `C` puts the camera on the Explorer.
- A pan stops the follow of the Explorer. `C` starts it again. The resource `CameraFollow` holds the state.
- A left click selects one unit, and a left drag selects the units of the player inside the box. A click on no unit clears the selection.
- A right click sends the selected units of the player to the tile under the pointer. `tile_at` finds that tile, also on raised ground.
- A ring at the feet of a unit shows that it is selected.
- `main` adds the plugin only for the window. The headless mode has no input.
- The empty system `unit_order_system` goes.
- `README.md`, `docs/api.md`, `docs/architecture.md` and `docs/design.md` describe the delivered controls. Gather orders and the Q/E turn stay planned.

## Capabilities

### New Capabilities

- `player-controls`: how the player moves the camera, selects units and gives move orders.

### Modified Capabilities

None.

## Impact

- `Cargo.toml` turns on the feature `pan_camera` of `bevy`, which adds the crate `bevy_camera_controller` 0.20.1.
- `src/game/input.rs`, `src/engine/renderer/`, `src/game/unit.rs`, `src/game/ui.rs`, `src/main.rs`, `tests/input_tests.rs`, `tests/visuals_tests.rs`.
- New public API: `PlayerInputPlugin`, `PLAYER_TEAM`, `is_drag`, `is_in_box`, `move_target`, `CameraFollow`, `tile_at` and `SelectionMarker`.
- The change fits in one pull request.

## Feasibility

- `PanCamera` of `bevy_camera_controller` 0.20.1 pans with one key for each direction, and it writes the zoom to the scale of the camera `Transform`. Its zoom keys are reversed, and its pan with the mouse can stay at double speed, as `design.md` tells.
- `bevy_picking` 0.20.1 sends `PointerPress` to the entity under the pointer and then to the window. It sends `PointerClick` only when the release is on the same entity as the press.
- `isometric_to_grid` has no elevation parameter. For a point on a tile one level high, it gives a point half a cell farther in x and in y.

## Existing Tool Considered

Bevy covers the pan, the zoom, the picking and the drag events, and it is already a dependency. The alternatives check of 2026-12-07 in the issue names `bevy_pancam`: its pan with keys stops when the window has no pointer position, and it has no selection or orders. The glue code costs about 25k tokens to build, keep and fix. The change deletes `unit_order_system`.
