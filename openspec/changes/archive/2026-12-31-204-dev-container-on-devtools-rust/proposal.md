# Proposal: #204

## Why

The dev container is on Debian 12 with no digest, and it installs 18 Debian packages, a toolchain update and a Rust
target each time that a person creates it (#204). Each create needs the network, and two containers can have different
contents.

## What Changes

- The new `.devcontainer/Dockerfile` starts from `ghcr.io/dan-petty/devtools/rust`, at a release tag and its digest.
  It installs the 16 packages that the image does not have, and the target `wasm32-unknown-unknown`.
- `postCreateCommand` and the Feature `github-cli` go away. The Feature `desktop-lite` stays.
- `devcontainer.json` now has the settings that the old image had in its label: the two debugger settings and the
  excluded `target` folder. It also puts `~/.cargo/bin` on `PATH`, because `cargo install` uses that folder.
- The README names the image in place of Debian Bookworm.
- No spec delta: the game and its builds do not change.
- Fits in one pull request.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None.

## Impact

- Code: `.devcontainer/Dockerfile`, `.devcontainer/devcontainer.json`, `.devcontainer/devcontainer-lock.json`,
  `README.md`.
- Renovate updates the image of the `Dockerfile`, so Rust and the packages of the image change in a commit.

## Feasibility

Confirmed on 2026-12-31 on linux/amd64, with `devcontainer build` and `devcontainer up` 0.93.0 and Podman:

- The container starts with the user `vscode` (UID 1000), and `cargo` uses the channel `stable` with no download.
- `setarch -R true` fails without the debugger settings and passes with them. A command in `~/.cargo/bin` starts by its
  name.
- The target `wasm32-unknown-unknown`, rust-analyzer, clang and lld are there. `pkg-config` finds the 9 libraries that the
  list of packages gives.
- `xvfb-run` starts a virtual display, and `vulkaninfo` lists the software renderer llvmpipe.
- The desktop of `desktop-lite` answers on port 6080 with status 200.

## Existing Tool Considered

The image is maintained in dan-petty/devtools. The change builds no tool and deletes no internal code.
