# Design

## Decisions

- **Delete the x86_64 block.** Since Rust 1.90 the toolchain links with its bundled `rust-lld` on `x86_64-unknown-linux-gnu` (rust-lang/rust#140525). `rust-toolchain.toml` sets `stable`, and `bevy` 0.20.1 needs a newer Rust than 1.90.
- **Keep the aarch64 block and document its packages.** The default of Rust 1.90 is for x86_64 only. The README marks clang and lld as necessary on aarch64 hosts only.
- **Add the C toolchain to the README.** Rust calls `cc` to link. The clang override hid this need.
- **Delete the `[env]` block.** Bevy uses `CARGO_MANIFEST_DIR` when `BEVY_ASSET_ROOT` is not set, and that is the root of the repository under `cargo run`.
- **Keep clang and lld in the dev container.** Its image has an arm64 variant, and the aarch64 block needs both packages there.

## Rejected alternatives

- **Add clang and lld to the README for each host.** On x86_64 it adds two packages that give no benefit.
- **Set `BEVY_ASSET_ROOT` to the root of the repository.** It repeats the default of Bevy.
- **Enable the `file_watcher` feature of Bevy.** The variable never gave hot reload, and no code loads an asset that a watcher could reload.
