# Tasks

## 1. Camera

Kind: behavior.

- [x] 1.1 Add the tests of the pan, the zoom, the follow and the key `C`
  - Verification: `$ cargo test --test input_tests` reports these tests failing with an empty `PlayerInputPlugin`
- [x] 1.2 Add `PlayerInputPlugin` with the pan camera of Bevy, and `CameraFollow`
  - Verification: `$ cargo test --test input_tests camera` passes

## 2. Selection and orders

Kind: behavior.

- [x] 2.1 Add the tests of the click, the box, the order, the tile at a point and the marker
  - Verification: `$ cargo test --test input_tests --test visuals_tests` reports these tests failing
- [x] 2.2 Add the selection, the orders, `tile_at` and the marker, and delete `unit_order_system`
  - Verification: `$ cargo test --test input_tests --test visuals_tests` passes
- [x] 2.3 Run the headless mode with no GPU
  - Verification: `$ cargo run -- --headless --ticks 120` exits with status 0
- [x] 2.4 Use each control in the window
  - Verification: with real key and mouse events, a click selects one unit and shows its ring, a click on no unit clears the selection, a drag selects both units, a right click moves them, a middle-mouse drag and WASD pan, the wheel, `=` and `-` zoom, and `C` puts the camera on the Explorer

## 3. Documents

Kind: documents. Changes: `README.md`, `docs/api.md`, `docs/architecture.md`, `docs/design.md`.

- [x] 3.1 Describe the delivered controls, and keep gather orders and the Q/E turn as planned
  - Verification: `$ git grep -n 'issues/12)' -- README.md docs` prints no line
