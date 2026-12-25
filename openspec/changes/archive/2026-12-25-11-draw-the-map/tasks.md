# Tasks

## 1. The drawn map

Kind: behavior.

- [x] 1.1 Add the tests of the meshes, the colors, the tint, the elevation of the units, the draw order and the depth of the camera
  - Verification: `$ cargo test --test visuals_tests` reports these tests failing with an empty `VisualsPlugin`
- [x] 1.2 Add `VisualsPlugin`, and add it to the app of the window in `main`
  - Verification: `$ cargo test --test visuals_tests drawn` passes
- [x] 1.3 Put the camera at depth 0, give units the elevation of their tile, and give units and features one common depth above the ground
  - Verification: `$ cargo test --test visuals_tests` passes
- [x] 1.4 Run the headless mode with no GPU
  - Verification: `$ cargo run -- --headless --ticks 120` exits with status 0
- [x] 1.5 Look at the window by day and by night
  - Verification: a screenshot of `cargo run` near noon and one near midnight show the map, the two units and the features, and the tiles are darker at midnight

## 2. The unused shader and the empty system

Kind: deletion.

- [x] 2.1 Delete `assets/shaders/tile_dynamic.wgsl` and `tile_update_system`
  - Verification: `$ git grep -n -e tile_dynamic -e tile_update_system -- src assets docs README.md` prints no line

## 3. Documents

Kind: documents. Changes: `README.md`, `docs/api.md`, `docs/architecture.md`.

- [x] 3.1 Describe the drawn map as existing behavior
  - Verification: `$ git grep -n 'issues/11)' -- README.md docs` prints no line
