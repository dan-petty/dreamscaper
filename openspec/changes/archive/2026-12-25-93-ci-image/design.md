# Design

## Decisions

- **One tag for `main` and one for the other branches.** A run on `main` moves `stable`, and a run on another branch moves `branch`. `ci.yml` names `stable`, so Renovate offers only an image that `main` built. A pull request pins the digest of its own `branch` image, because the digest alone selects the image.
- **Test the image with no network.** `cargo fmt --version` in the folder of the repository makes rustup read `rust-toolchain.toml`. With no network, a missing part of the toolchain fails there. In a job, rustup downloads the part without an error, and the install is back.
- **Install `zstd`.** The cache of a Bevy build is large, and gzip makes each save and restore slower.
- **Set `RUSTUP_TOOLCHAIN` in the hosted legs.** Without it, rustup updates the toolchain of the runner image to add the target `wasm32-unknown-unknown`, which these legs do not use.
- **Use the `docker` command of the runner.** The workflow then needs no external action to log in, build and push.
- **Build on Sunday.** The weekly run of `ci.yml` on Monday then checks the new image after Renovate updates the digest.

## Rejected alternatives

- **The devtools image.** It holds no Rust toolchain, because the runner image that builds from it would pass its size limit.
- **An apt cache action, or a shared workflow that installs the packages.** Each is still a package install in a workflow.
- **`container: ${{ matrix.container }}` in the desktop matrix.** The documentation of the `github-actions` manager of Renovate names no matrix value, so no update of the digest is sure.
- **The tag `stable` for each branch.** Renovate would then offer the image of an unmerged pull request to `main`.
- **`clang` and `lld` in the image.** Rust links with its bundled `rust-lld` on x86_64 Linux.
