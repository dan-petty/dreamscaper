# Proposal: #4

## Why

`.cargo/config.toml` sets `linker = "clang"` with `-fuse-ld=lld` for x86_64 and aarch64 Linux. The Linux prerequisites of the README do not name clang or lld, so a build that follows the README stops with ``linker `clang` not found`` (#4). On x86_64 the override gives no benefit: Rust links with its bundled `rust-lld` there by default. The same file sets `BEVY_ASSET_ROOT` to `<repo>/assets`. Bevy adds the folder `assets` to that value, so the asset server reads `<repo>/assets/assets`. No code loads an asset through the asset server today, but the first load would fail.

## What Changes

- `.cargo/config.toml` has no block for `x86_64-unknown-linux-gnu` and no `[env]` block. The block for `aarch64-unknown-linux-gnu` stays.
- The README lists clang and lld as Linux prerequisites for aarch64 hosts only. It also lists the C toolchain (`build-essential` or `gcc`), which gives the linker `cc` that Rust calls on x86_64.
- The jobs `check` and `build-desktop` of `.github/workflows/ci.yml` do not install clang and lld.
- `.devcontainer/devcontainer.json` does not install `mold`, which no file uses. It keeps clang and lld, because the container also runs on aarch64 hosts.
- The change alters build configuration, a workflow and documents, and no behavior of the game. It sets `skip_specs: true`.
- The change fits one pull request.

## Impact

- An x86_64 Linux build needs no clang and no lld.
- `cargo run` resolves the asset base path to `<repo>/assets`.

## Feasibility

- In an Ubuntu 24.04 container with only the packages of the README, `cargo build` stops with ``linker `clang` not found``. Without the x86_64 block it stops with ``linker `cc` not found``, because no package of the list brings a C compiler. This is why the README also gains the C toolchain.
- With `build-essential` and no clang, lld or mold in the container, `cargo build` exits 0. `readelf -p .comment` on the binary shows `Linker: LLD`, which is the bundled `rust-lld`.
- `get_base_path` in `src/io/file/mod.rs` of `bevy_asset` 0.20.1 reads `BEVY_ASSET_ROOT` first and `CARGO_MANIFEST_DIR` second. `FileAssetReader::new` joins the folder `assets` to the result.
- `cargo run` with `RUST_LOG=bevy_asset=debug` logs the base path `<repo>/assets/assets` with the `[env]` block and `<repo>/assets` without it.

## Existing Tool Considered

`rust-lld`, which the Rust toolchain bundles, covers the linker need on x86_64. Bevy covers the asset base path with `CARGO_MANIFEST_DIR`. The change adds no code, and it deletes the x86_64 linker block and the `[env]` block.
