# dreamscaper

> **An early prototype of an isometric real-time strategy game in Rust with the Bevy engine.**

[![CI](https://github.com/dan-petty/dreamscaper/actions/workflows/ci.yml/badge.svg)](https://github.com/dan-petty/dreamscaper/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust: latest stable](https://img.shields.io/badge/Rust-latest%20stable-orange.svg)](https://www.rust-lang.org/)
[![Bevy version](https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2Fdan-petty%2Fdreamscaper%2Fmain%2FCargo.toml&query=%24.dependencies.bevy.version&label=Bevy&color=blue)](https://bevyengine.org/)
[![Browser: WebGL2](https://img.shields.io/badge/Browser-WebGL2-green.svg)](https://www.khronos.org/webgl/)

`dreamscaper` takes its ideas from classic isometric RTS games such as *Age of Empires* and *Command & Conquer*. The goal is a living map: the ground changes with the time of day, and large groups of units find their own way across it.

The world simulation runs today. Terrain forms outward from an Explorer, a day clock advances, and each tile changes its moisture and temperature. Units move to their targets and keep apart. You can run it headless, or in a window that draws the map, the units and a live text status. In the window you move the camera, select units and send them over the map.

---

## 🌟 What Runs Today

- **Terrain generation**: A 32 x 32 map gets its elevation, water, sand, meadow, forest and stone from one JSON file. The terrain forms in a wave that starts at the Explorer, and trees, stones and flora are placed on finished tiles.
- **Day clock**: A configurable clock gives the height of the sun and tells day from night.
- **Reactive tiles**: Tiles collect moisture and cool down at night. They dry and warm up by day.
- **Unit movement**: Units steer to their targets, each at its own speed, and keep a distance from each other. The Explorer patrols the map in a widening circle.
- **Isometric 2:1 projection**: Functions convert grid positions to screen positions and back. Each entity gets a screen position and a draw depth, and the camera follows the Explorer.
- **Drawn map**: The window draws each tile as a diamond in the color of its type, and trees, stones, flora and units as simple shapes on top. The tiles darken at night and brighten toward noon.
- **Player controls**: You pan and zoom the camera, select units with a click or a box, and send them to a tile. A ring shows which units are selected.
- **Text status**: The window shows the time of day, the position of the Explorer and the progress of the terrain.
- **Headless mode**: The same simulation runs without a window, for example on a server or in a script.
- **Desktop and browser builds**: CI builds Linux, Windows, macOS and WebAssembly from one codebase. The browser build uses WebGL2.
- **Modular Bevy plugins**: Engine code and game code are separate, and each subsystem is its own plugin.

---

## 🗺️ Planned

- [ ] Gather orders, a drawn selection box, and a turn of the view with Q and E.
- [ ] Unit steering on the GPU. A draft WGSL compute shader is in `assets/shaders/ai_compute.wgsl`, and no code loads it yet.
- [ ] Multi-tile structure placement and building construction queues.
- [ ] Fog of war.
- [ ] Deterministic lockstep network multiplayer.
- [ ] Android and iOS apps.

The full vision is in [docs/design.md](docs/design.md).

### Controls

| Input | Action | Description |
|---|---|---|
| **Left Click** | Select Unit | Selects the unit under the cursor. A click on no unit clears the selection |
| **Left Drag** | Box Select | Selects your units inside the rectangle of the drag. The rectangle is not drawn yet |
| **Right Click** | Move Order | Sends the selected units to the tile under the cursor. The Explorer goes back to its patrol after it arrives |
| **WASD / Middle Drag** | Pan Camera | Moves the camera over the map and stops the follow of the Explorer |
| **Scroll Wheel / = and -** | Zoom | Zooms in and out |
| **C** | Follow Explorer | Puts the camera on the Explorer and follows it again |

---

## 🏛️ Engine Architecture

The codebase separates reusable engine code (`dreamscaper::engine`) from game logic (`dreamscaper::game`):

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
+v---+ +--v---+          +--v---+ +--v---+             +--v---+  +--v---+  +--v--+
|Rend| |  AI  |          | Res  | | ECS  |             | Map  |  | Unit |  | UI  |
+----+ +------+          +------+ +------+             +------+  +------+  +-----+
```

### Module Responsibilities

| Module | Location | Responsibility |
|---|---|---|
| **Renderer** | `src/engine/renderer/` | 2:1 isometric projection math, screen position and draw depth of each entity, a camera that follows the Explorer, and the meshes, colors and day/night tint of the window |
| **AI** | `src/engine/ai/` | CPU steering that moves each unit to its target and keeps units apart |
| **Resources** | `src/engine/resources/` | Day clock (`GameTimeOfDay`), environment settings, and the embedded `terrain_config.json` parameters |
| **Core ECS** | `src/engine/ecs/` | Spatial coordinates (`ContinuousPosition`, `GridPosition`, `IsometricCoordinates`), `Unit`, and `DynamicTile` components |
| **Game Map** | `src/game/map.rs` | Terrain generation, the wave that forms the terrain, landscape features, and tile moisture and temperature |
| **Game Units** | `src/game/unit.rs` | Spawning of the Explorer and a Scout with their attributes, and patrol targets for the Explorer |
| **Game Input** | `src/game/input.rs` | Camera controls, unit selection and move orders of the window |
| **Game UI** | `src/game/ui.rs` | Text status with the time of day, the position of the Explorer and the terrain progress |

---

## 📁 Repository Layout

```
.
├── assets/
│   ├── data/
│   │   └── terrain_config.json      # Terrain generation parameters, embedded at compile time
│   └── shaders/
│       └── ai_compute.wgsl          # Draft of unit steering in WGSL, not loaded yet
├── docs/
│   ├── api.md                       # Public plugins, resources and coordinate functions
│   ├── architecture.md              # Subsystems, build targets and planned systems
│   └── design.md                    # Target game design and gameplay vision
├── scripts/
│   ├── build.sh                     # Build script (desktop and wasm)
│   ├── run.sh                       # Quick runner for desktop and WebAssembly
│   └── setup_dev.sh                 # Environment setup script for targets and dependencies
├── src/
│   ├── engine/                      # Core reusable engine plugins
│   │   ├── ai/                      # Unit steering
│   │   ├── ecs/                     # Common components & coordinate definitions
│   │   ├── renderer/                # Isometric camera, projection math & visuals
│   │   ├── resources/               # Day clock, environment & terrain config
│   │   └── engine_plugin.rs         # Root EnginePlugin aggregating engine subsystems
│   ├── game/                        # RTS title logic (map, units, controls, HUD)
│   ├── lib.rs                       # Library entry point
│   └── main.rs                      # Binary entry point and Bevy App bootstrap
├── tests/
│   ├── cli_tests.rs                 # Integration test of a bounded headless run of the binary
│   ├── engine_tests.rs              # Unit tests for isometric math and the day clock
│   ├── input_tests.rs               # Integration tests of the controls: camera, selection, orders
│   ├── integration_tests.rs         # Integration tests of the app: plugins, terrain wave, unit movement
│   └── visuals_tests.rs             # Integration tests of the drawn map: colors, tint, draw order
├── .cargo/
│   └── config.toml                  # Target overrides and wasm-server-runner configuration
├── .devcontainer/
│   └── devcontainer.json            # VS Code Dev Container with graphics/audio toolchains
├── .github/workflows/
│   ├── ci-image.yml                 # Builds and publishes the image of the Linux CI jobs
│   └── ci.yml                       # Matrix CI (Linux, Windows, macOS, WebAssembly)
├── ci/
│   └── Dockerfile                   # Image of the Linux CI jobs: Bevy libraries and Rust toolchain
├── Cargo.toml                       # Package manifest, dependencies, and profiles
├── LICENSE                          # MIT License
└── README.md
```

---

## ⚙️ Cargo Features

`dreamscaper` has these feature flags:

| Feature | Default | Description |
|---|---|---|
| `dev` | No | Enables `bevy/dynamic_linking` for faster local rebuilds |
| `wasm` | No | Enables the `webgl2` feature for browser deployments |
| `webgl2` | No | Enables `bevy/webgl2`, the renderer of the browser build |
| `android` | No | Enables `bevy/android-game-activity`. No app build uses it yet |
| `ios` | No | Empty. It is reserved for a planned app |

---

## 🛠️ Getting Started & Building

### 1. Prerequisites

- **Rust Toolchain**: Latest stable Rust. `rust-toolchain.toml` selects the `stable` channel.
- **Linux Packages** (Ubuntu / Debian):
  ```bash
  sudo apt-get update && sudo apt-get install -y \
    build-essential pkg-config libx11-dev libasound2-dev libudev-dev \
    libxkbcommon-x11-0 libvulkan-dev libwayland-dev libxkbcommon-dev
  # aarch64 hosts only: the linker that .cargo/config.toml sets
  sudo apt-get install -y clang lld
  ```
- **Fedora**:
  ```bash
  sudo dnf install -y gcc pkg-config libX11-devel alsa-lib-devel systemd-devel vulkan-loader-devel
  # aarch64 hosts only: the linker that .cargo/config.toml sets
  sudo dnf install -y clang lld
  ```
- **Arch Linux**:
  ```bash
  sudo pacman -S --needed gcc pkgconf alsa-lib systemd vulkan-icd-loader
  # aarch64 hosts only: the linker that .cargo/config.toml sets
  sudo pacman -S --needed clang lld
  ```
- **macOS & Windows**: Graphics drivers and native linkers are supported out-of-the-box (Metal on macOS, DirectX 12 / Vulkan on Windows).

---

### 2. Desktop Development (Fast Iteration)

Run with dynamic linking for rapid local iteration:

```bash
cargo run --features dev
```

For an optimized release build:

```bash
cargo run --release
```

---

### 3. WebAssembly (Browser)

Build and run in the browser with WebGL2:

```bash
# Add Wasm target & runner
rustup target add wasm32-unknown-unknown
cargo install wasm-server-runner

# Run web build
cargo run --target wasm32-unknown-unknown --features wasm
```

---

### 4. Cross-Platform Compilation Scripts

Use the included [`scripts/build.sh`](scripts/build.sh) helper:

```bash
./scripts/build.sh host       # Compile native desktop binary (target/release/dreamscaper)
./scripts/build.sh wasm       # Compile WebAssembly package
./scripts/build.sh dev        # Fast compile with dynamic linking
```

---

### 5. Headless Mode

Run the simulation without a window, for example on a server or in a script:

```bash
cargo run -- --headless              # Run until you stop it
cargo run -- --headless --ticks 120  # Exit with status 0 after 120 updates

# The same runs with dynamic linking
./scripts/run.sh headless
./scripts/run.sh ticks 120
```

- `--headless` selects headless mode. On Linux, the app also selects it when `DISPLAY` and `WAYLAND_DISPLAY` are not set.
- `--ticks <N>` stops a headless run after N updates. The windowed client ignores it.
- `-h` and `--help` print the flags. An unknown flag or a bad `--ticks` value stops the app with a usage error.

---

## 🧪 Testing & Code Quality

Execute the automated test suite:

```bash
# Run unit and integration tests
cargo test

# Check code formatting
cargo fmt --all -- --check

# Run static analysis and clippy lints
cargo clippy --all-targets --all-features -- -D warnings
```

### CI Image

The Linux jobs of [`ci.yml`](.github/workflows/ci.yml) install nothing. They run in the image `ghcr.io/dan-petty/dreamscaper-ci`, which holds the Linux packages of Bevy and the stable Rust toolchain. To change what it holds:

1. Edit [`ci/Dockerfile`](ci/Dockerfile) and push your branch. [`ci-image.yml`](.github/workflows/ci-image.yml) builds the image, tests it and shows its digest in the run summary.
2. Set that digest in each `container.image` of `ci.yml` and push again.

On `main`, and each Sunday, `ci-image.yml` moves the tag `stable` to a new image. Renovate then updates the digest in `ci.yml`, so a new Rust release reaches CI in its own pull request.

---

## 🐳 Dev Container Support

This repository includes a fully configured [VS Code Dev Container](.devcontainer/devcontainer.json) based on Debian Bookworm with:
- Pre-installed Rust stable and `wasm32-unknown-unknown` target.
- Pre-installed Linux audio (`ALSA`), `udev`, and `Vulkan` libraries.
- Pre-configured `rust-analyzer` and `lldb` debugging extensions.

---

## 📄 License

This project is licensed under the [MIT License](LICENSE).
