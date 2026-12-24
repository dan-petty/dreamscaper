# Proposal: #10

## Why

The README, the pages in `docs/` and the manifest claim features that `src/` does not have: GPU steering, WebGPU in the browser, controls, day/night shading and mobile builds (#10). They also give old Bevy and Rust versions. A reader who opens the source finds the difference in minutes.

## What Changes

- The README opens with what the project is: an early prototype. "What Runs Today" lists only behavior that exists, and "Planned" lists the rest as open entries with links to their issues.
- The Bevy badge reads the version from `Cargo.toml`. No other line in the README or in `docs/` gives a Bevy or a minimum Rust version.
- The controls table is under "Planned Controls". The browser build is described as WebGL2. The Cargo features table matches `[features]`.
- `docs/api.md` names only symbols that exist, with their real signatures. `docs/architecture.md` separates what exists from the planned systems. `docs/design.md` starts with a line that marks it as the target design.
- The `description` in `Cargo.toml` and the first line of `src/lib.rs` use the text of the README. The keyword `compute-shader` is gone.
- The change alters documents and package metadata, and no behavior of the game. It sets `skip_specs: true`.
- The change fits one pull request.

## Impact

- The README, the GitHub Pages site and the package metadata agree with the code.

## Feasibility

Each claim was compared with `src/`:

- No file loads a WGSL shader, reads the mouse or the keyboard, or draws a sprite or a mesh. The window shows only the text of `src/game/ui.rs`.
- `dispatch_ai_compute` steers on the CPU at 6.0 tiles per second. At 60 updates per second a step is at most 0.1 tiles, and `round()` returns the start cell. So the documents list unit movement as planned (#3).
- `cargo metadata --no-deps` shows `wasm = ["webgl2"]`, `android = ["bevy/android-game-activity"]` and `ios = []`.
- The shields.io badge returns the version of `Cargo.toml`.

## Existing Tool Considered

The dynamic TOML badge of shields.io (https://shields.io/badges/dynamic-toml-badge) covers the Bevy version. The change adds no code.
