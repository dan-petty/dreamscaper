# Design

## Decisions

- **The press of the button selects and orders.** A unit moves up to about 30 pixels in the 100 ms between the press and the release, and its body is 14 pixels wide. `PointerClick` is not sent when the unit has moved away, and at the release the pointer is over the ground.
- **Only units are pickable.** Bevy sends the event of a tile or a tree to the window in any case. With `MeshPickingSettings.require_markers`, the ray cast skips the triangles of the 1,024 tiles.
- **A drag of 4 logical pixels or more is a box.** The end of the drag comes after the press, so the box replaces the selection of the press. No state is necessary between the two.
- **`tile_at` tests each tile against the point.** It uses the elevation of each tile, and takes the tile in front where a raised tile covers another one. An order is rare, so 1,024 tests are cheap.
- **The target is the middle of the tile.** The origin of a cell is the corner of its diamond, so a unit on the origin stands on four tiles.
- **Only units of team 1 take orders.** A click also selects a unit of another team, so that a later change can show its data.
- **The Explorer goes back to its patrol after an order.** `explorer_patrol_system` sets a new target when the Explorer has none. An order replaces the target, so the patrol waits until the Explorer arrives.
- **The follow runs after the transforms, and the keys between the two.** `C` then puts the camera exactly on the Explorer, and a pan key stops the follow in the same update.
- **The code swaps the two zoom keys of `PanCamera`.** `run_pancamera_controller` of Bevy 0.20.1 zooms out with `key_zoom_in`. The source of Bevy on 2026-12-25 still does so. The test of the keys fails when Bevy corrects this.
- **The pan with the mouse is an observer of the game.** Bevy adds an observer for each drag start and forgets the first one when a second button starts a drag. The pan then stays at double speed.
- **The text status is not pickable.** It covers a part of the map, and a click on it must reach the unit below.
- **The tests of the pointer run the plugins of the window.** They have no display and no GPU, and they send window events. A test that triggers a pointer event by hand passes also when no unit is pickable.

## Rejected alternatives

- **`Pointer<Click>` observers on each unit, as in the issue.** See the first decision.
- **`isometric_to_grid` for the ordered cell, as in the issue.** Most of the map is one level high or higher, where it gives a wrong cell for most points of a tile.
- **A zoom through the scale of `Projection`, as in the design of the issue.** `PanCamera` writes the scale of the `Transform`.
- **`bevy_pancam`.** Its pan with keys needs a pointer position.
- **A pan with the arrow keys.** `PanCamera` takes one key for each direction, and `docs/design.md` names only WASD.
