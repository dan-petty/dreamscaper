# Design

## Decisions

- **A click is the release of the button.** The camera follows the Explorer, so the entity under a pointer that stands still can change between the press and the release. `PointerClick` is then not sent, and the click is lost.
- **Only units are pickable.** Bevy sends the event of a tile or a tree to the window in any case. With `MeshPickingSettings.require_markers`, the ray cast does not test the 1,024 tiles.
- **A drag of 4 logical pixels or more is a box.** Bevy sends the end of the drag after the release, so the box replaces the selection of the click. No state is necessary between the two.
- **`tile_at` tests each tile against the point.** It uses the elevation of each tile, and takes the tile in front where a raised tile covers another one. An order is rare, so 1,024 tests are cheap.
- **The target is the middle of the tile.** The origin of a cell is the corner of its diamond, so a unit on the origin stands on four tiles.
- **Only units of team 1 take orders.** A click also selects a unit of another team, so that a later change can show its data.
- **The Explorer goes back to its patrol after an order.** `explorer_patrol_system` sets a new target when the Explorer has none. An order replaces the target, so the patrol waits until the Explorer arrives.
- **The follow runs after the transforms, and the keys between the two.** `C` then puts the camera exactly on the Explorer, and a pan key stops the follow in the same update.

## Rejected alternatives

- **`Pointer<Click>` observers on each unit, as in the issue.** See the first decision.
- **`isometric_to_grid` for the ordered cell, as in the issue.** Most of the map is one level high or higher, where it gives a wrong cell for most points of a tile.
- **A zoom through the scale of `Projection`, as in the design of the issue.** `PanCamera` writes the scale of the `Transform`.
- **`bevy_pancam`.** Its pan with keys needs a pointer position.
- **A pan with the arrow keys.** `PanCamera` takes one key for each direction, and `docs/design.md` names only WASD.
